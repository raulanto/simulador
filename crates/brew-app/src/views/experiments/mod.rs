//! Pestaña «Experimentos» (ADR 0007). Arriba la lista de experimentos en tarjetas (con asa para
//! repartir el alto); debajo el elegido: definición en secciones plegables (`define.rs`), la
//! corrida con su avance (`run.rs`) y los resultados con tarjetas, gráfica, corridas anteriores
//! y tablas (`results.rs`, `tables.rs`).

mod chart;
mod define;
mod results;
mod run;
mod tables;
mod variables;

use brew_core::experiment::{Experiment, ExperimentRun, field_problems};
use brew_core::{Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    feedback::EmptyState,
    primitives::{IconName, Tooltip},
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::app::PlantWindow;
use crate::views::{act_cx, form};

/// Cifras con coma decimal y decimales según la magnitud (`views::format`).
pub(super) fn num(v: f64) -> String {
    crate::views::format::number(v)
}

/// El estado de un experimento en una insignia: corriendo, sin corridas, cancelada o con fecha.
fn state(w: &PlantWindow, e: &Experiment, last: Option<&ExperimentRun>) -> Badge {
    if w.experiments
        .job
        .as_ref()
        .is_some_and(|j| j.experiment.id == e.id)
    {
        return Badge::new("Corriendo").tone(Tone::Info);
    }
    match last {
        None => Badge::new("Sin corridas").tone(Tone::Neutral),
        Some(r) if r.cancelled => Badge::new("Cancelada").tone(Tone::Warning),
        Some(r) if r.summary.iter().any(|s| s.wide()) => Badge::new("IC ancho").tone(Tone::Warning),
        Some(_) => Badge::new("Listo").tone(Tone::Success),
    }
}

fn card(
    w: &PlantWindow,
    plant: &Plant,
    e: &Experiment,
    on: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let last = plant.project.experiments.runs_of(&e.id).next();
    let when = last.map_or("Nunca corrido".to_string(), |r| {
        format!("Última: {}", r.at.strftime("%Y-%m-%d %H:%M"))
    });
    let id = e.id.clone();
    div()
        .id(format!("exp-tarjeta-{}", e.id))
        .w(px(220.0))
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .rounded_lg()
        .border_1()
        .border_color(if on { colors.accent } else { colors.border })
        .bg(if on { colors.hover } else { colors.surface })
        .cursor_pointer()
        .hover(|s| s.bg(colors.hover))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(e.name.clone()),
                )
                .child(state(w, e, last)),
        )
        .child(div().text_xs().text_color(colors.fg_muted).child(format!(
            "{} réplicas · {} min · {} variables",
            e.replications,
            num(e.duration_s / 60.0),
            e.responses.len()
        )))
        .child(div().text_xs().text_color(colors.fg_muted).child(when))
        .children(
            last.and_then(|r| r.summary.first())
                .filter(|s| s.n > 0)
                .map(|s| {
                    div().text_xs().text_color(colors.fg_muted).child(format!(
                        "{}: {} ± {}",
                        e.responses
                            .first()
                            .map_or(String::new(), |k| k.label(&plant.project)),
                        num(s.mean),
                        num(s.half_width)
                    ))
                }),
        )
        .on_click(act_cx(this, move |w, cx| {
            w.pick_experiment(Some(id.clone()), cx)
        }))
}

fn list(
    w: &PlantWindow,
    plant: &Plant,
    d: &Experiment,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let ex = &plant.project.experiments;
    if ex.list.is_empty() {
        return EmptyState::new("exp-vacio", IconName::Dices, "Aún no hay experimentos")
            .body(
                "Un experimento corre el proyecto muchas veces con semillas distintas y resume \
                 cada variable con su intervalo de confianza. Abajo está uno nuevo listo para \
                 guardar.",
            )
            .into_any_element();
    }
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .children(
            ex.list
                .iter()
                .map(|e| card(w, plant, e, e.id == d.id, this, cx)),
        )
        .child(
            div()
                .id("exp-nuevo-tip")
                .tooltip(Tooltip::text(
                    "Un experimento nuevo con lo mínimo para correr",
                ))
                .child(
                    Button::new("exp-nuevo", "Nuevo")
                        .icon(IconName::Plus)
                        .variant(ButtonVariant::Ghost)
                        .disabled(!can)
                        .on_click(act_cx(this, |w, cx| w.pick_experiment(None, cx))),
                ),
        )
        .into_any_element()
}

pub fn experiments_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let can = plant.can(&w.user, Permission::EditRules);
    let busy = w.experiments.job.is_some();
    let Some(d) = w.typed_experiment(cx) else {
        return div().p_4().child("Nada que mostrar.").into_any_element();
    };
    let saved = p.experiments.get(&d.id);
    let unsaved = saved != Some(&d);
    let why = field_problems(p, &d);
    let actions = vec![
        Button::new("exp-guardar", "Guardar")
            .icon(IconName::Save)
            .variant(ButtonVariant::Secondary)
            .disabled(!can || busy || !unsaved)
            .on_click(act_cx(this, |w, cx| {
                w.save_experiment(cx);
            }))
            .into_any_element(),
        Button::new("exp-duplicar", "Duplicar")
            .icon(IconName::Copy)
            .variant(ButtonVariant::Ghost)
            .disabled(!can || saved.is_none())
            .on_click(act_cx(this, |w, cx| w.duplicate_experiment(cx)))
            .into_any_element(),
        Button::new("exp-quitar", "Quitar")
            .icon(IconName::Trash2)
            .variant(ButtonVariant::Ghost)
            .disabled(!can || busy || saved.is_none())
            .on_click(act_cx(this, |w, cx| w.remove_experiment(cx)))
            .into_any_element(),
    ];
    let mut title = d.name.clone();
    if unsaved {
        title.push_str(if saved.is_none() {
            " · nuevo"
        } else {
            " · sin guardar"
        });
    }
    // La lista va en las dos subpestañas: elegir un experimento sirve para ver y para editar.
    let cards = || {
        crate::views::pages::split(
            "exp-lista",
            w,
            form::section("Experimentos", "", cx)
                .child(list(w, plant, &d, can, this, cx))
                .into_any_element(),
            cx,
        )
    };
    let mut body = vec![cards(), run::run_section(w, plant, &d, &why, this, cx)];
    body.extend(results::results(w, plant, &d, this, cx));
    let configure = vec![
        cards(),
        define::definition(w, plant, &d, &why, can, this, cx),
    ];
    crate::views::result_tabs::page(
        w,
        plant,
        crate::app::store_form::Sheet::Experiments,
        this,
        crate::views::result_tabs::Tabbed {
            id: "pagina-experimentos",
            title,
            detail: "Réplicas con semillas distintas, intervalo de confianza del 95 % y corridas \
                     guardadas.",
            actions,
            results: body,
            configure,
            pending: unsaved,
        },
        cx,
    )
}
