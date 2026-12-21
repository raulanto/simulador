//! Pestaña «Sensores»: cada sensor con su lectura en vivo, su rango y su icono para
//! graficarlo, su diagnóstico, unidad, alarmas y falla simulada (`sensor_detail.rs`); debajo,
//! la gráfica del elegido.

use brew_core::catalog::isa;
use brew_core::{Equipment, Permission, Plant, Sensor};
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    forms::Choice,
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::trend::trend;
use crate::views::{act, act_cx, readout};

fn sensor_line(s: &Sensor) -> String {
    let unit = s.unit.symbol();
    format!(
        "Rango {} a {} {unit} · resolución {}",
        s.range.min, s.range.max, s.resolution,
    )
}

/// Qué mide y con qué, normalizado: magnitud ISO 80000, unidad con su código UCUM y el
/// instrumento del catálogo con su principio, norma y señal.
pub(crate) fn normalized(plant: &Plant, s: &Sensor) -> Vec<String> {
    let letters: String = s.tag.chars().take_while(char::is_ascii_uppercase).collect();
    let function = letters.get(1..).unwrap_or_default();
    let mut out = vec![
        format!(
            "{} de {} · {}",
            isa::describe(function),
            s.kind.label().to_lowercase(),
            s.kind.quantity()
        ),
        format!("Unidad {} (UCUM «{}»)", s.unit.symbol(), s.unit.ucum()),
    ];
    match plant.project.instrument_of(s) {
        Some(t) => {
            out.push(format!("{} · {}", t.name, t.principle));
            out.push(format!(
                "{} · {} · ± {:.3} {}",
                t.standard,
                t.signal.label(),
                t.accuracy_abs(),
                s.unit.symbol()
            ));
        }
        None => out.push("Sin tipo de instrumento del catálogo".into()),
    }
    out
}

/// Cada sensor con su lectura en vivo y su botón para graficarlo; debajo, la tendencia.
pub fn sensors(
    w: &PlantWindow,
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Vec<gpui::AnyElement> {
    let can_edit = plant.can(&w.user, Permission::EditPlan);
    let own: Vec<&Sensor> = plant
        .project
        .sensors
        .iter()
        .filter(|s| s.equipment_id == e.id)
        .collect();
    let charted = own
        .iter()
        .find(|s| w.chart.as_ref() == Some(&s.id))
        .or(own.first())
        .copied();
    let mut rows: Vec<gpui::AnyElement> = own
        .iter()
        .map(|s| {
            let id = s.id.clone();
            let gone = s.id.clone();
            let (view, alarms) = (s.id.clone(), s.id.clone());
            let on = charted.is_some_and(|c| c.id == s.id);
            // Etiqueta, lectura y gráfica en una línea; los datos del sensor debajo.
            div()
                .flex()
                .flex_col()
                .text_sm()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(s.tag.clone()),
                        )
                        .child(
                            div()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(readout::reading(plant, s)),
                        )
                        .child(
                            IconButton::new(format!("graficar-{}", s.id), IconName::ChartLine)
                                .tooltip(format!("Graficar {} en vivo", s.tag))
                                .variant(if on {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Ghost
                                })
                                .on_click(act(this, move |w| w.show_trend(id.clone()))),
                        )
                        .child(
                            IconButton::new(format!("ver-{}", s.id), IconName::Eye)
                                .tooltip(format!("Ver el estado de {} en su pestaña", s.tag))
                                .variant(ButtonVariant::Ghost)
                                .on_click(act_cx(this, move |w, cx| {
                                    w.open_sensor(view.clone(), cx)
                                })),
                        )
                        .child(
                            IconButton::new(format!("alarmas-{}", s.id), IconName::Bell)
                                .tooltip(format!("Editar las alarmas de {}", s.tag))
                                .variant(ButtonVariant::Ghost)
                                .on_click(act_cx(this, move |w, cx| {
                                    w.open_alarms(alarms.clone(), cx)
                                })),
                        )
                        .child(
                            IconButton::new(format!("quitar-{}", s.id), IconName::Trash2)
                                .tooltip(format!("Quitar {}; no se puede si algo lo usa", s.tag))
                                .variant(ButtonVariant::Ghost)
                                .disabled(!can_edit)
                                .on_click(act(this, move |w| w.unmount_sensor(gone.clone()))),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().colors.fg_muted)
                        .child(sensor_line(s))
                        .children(normalized(plant, s).into_iter().map(|l| div().child(l))),
                )
                .child(super::sensor_detail::detail(w, plant, s, this, cx))
                .into_any_element()
        })
        .collect();
    rows.extend(charted.map(|s| trend(w, plant, s, cx).into_any_element()));
    rows.push(mount(w, e, plant, this, can_edit).into_any_element());
    rows
}

/// Montar un sensor nuevo: se elige el instrumento del catálogo y el dominio pone el tag
/// ISA-5.1 con el número del equipo.
fn mount(
    w: &PlantWindow,
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    can_edit: bool,
) -> impl IntoElement {
    let choices: Vec<Choice> = plant
        .project
        .instruments
        .iter()
        .map(|t| Choice::new(t.id.0.clone(), format!("{} · {}", t.letters(), t.name)))
        .collect();
    let pick = {
        let this = this.clone();
        let mut s = crate::views::form::select(
            format!("montar-{}", e.id),
            choices,
            Some("Instrumento del catálogo"),
            "Sin instrumentos en el catálogo",
        )
        .on_change(move |v, _, cx| {
            let id = brew_core::ElementId::new(v.to_string());
            this.update(cx, |w, cx| {
                w.form.mount = Some(id);
                cx.notify();
            })
        });
        if let Some(m) = &w.form.mount {
            s = s.selected(m.0.clone());
        }
        s
    };
    let on = e.id.clone();
    div()
        .flex()
        .gap_1()
        .items_center()
        .child(div().flex_1().child(pick))
        .child(
            IconButton::new(format!("montar-boton-{}", e.id), IconName::Plus)
                .tooltip("Montar un sensor de este instrumento; el tag ISA-5.1 sale del equipo")
                .variant(ButtonVariant::Outline)
                .disabled(!can_edit || w.form.mount.is_none())
                .on_click(act(this, move |w| w.mount_sensor(on.clone()))),
        )
}
