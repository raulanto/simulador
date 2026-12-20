//! Instrumentos del catálogo, agrupados por la variable que miden, y su ficha técnica con la
//! estructura de IEC 61987: identificación, medición, señal e instalación. Cada dato cita la
//! norma que lo define.

use brew_core::catalog::{RtdClass, Signal, isa};
use brew_core::{Permission, Plant, SensorKind};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::Switch,
    typography::Heading,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::pick::{list, select};
use super::sheet::{fact, section, text};
use crate::app::PlantWindow;
use crate::views::act_cx;

pub fn instruments(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let p = &plant.project;
    let can_edit = plant.can(&w.user, Permission::EditPlan);
    let variable = w.form.variable.unwrap_or(SensorKind::Temperature);
    let editing = w.form.instrument.as_ref().and_then(|id| p.instrument(id));
    let title = editing.map_or("Instrumento nuevo".to_string(), |t| {
        format!("Ficha de «{}»", t.name)
    });
    let function = w.form.text("inst-funcion", cx).to_uppercase();
    let meaning = match isa::function_problem(&function) {
        None => format!(
            "Tag {}{function}-101: {} de {}",
            variable.letter(),
            isa::describe(&function),
            variable.label().to_lowercase()
        ),
        Some(problem) => problem,
    };
    let unit = variable.unit();
    let mut sheet: Vec<AnyElement> = vec![
        Heading::h5(title).into_any_element(),
        section("Identificación (ISA-5.1)", cx).into_any_element(),
        text(w, "inst-nombre", "Nombre", "Modelo genérico, sin marca").into_any_element(),
        select(
            "inst-variable",
            &SensorKind::ALL,
            |v| format!("{} ({})", v.label(), v.letter()),
            Some(variable),
            &this,
            |w, v| w.form.variable = Some(v),
        )
        .disabled(editing.is_some_and(|t| {
            p.sensors
                .iter()
                .any(|s| s.instrument.as_ref() == Some(&t.id))
        }))
        .into_any_element(),
        text(w, "inst-funcion", "Función", &meaning).into_any_element(),
        section("Medición (ISO 80000, IEC 61987)", cx).into_any_element(),
        fact("Magnitud", variable.quantity().into(), cx).into_any_element(),
        fact(
            "Unidad",
            format!("{} · UCUM «{}»", unit.symbol(), unit.ucum()),
            cx,
        )
        .into_any_element(),
        text(
            w,
            "inst-principio",
            "Principio de medición",
            "Cómo convierte la variable en señal",
        )
        .into_any_element(),
        text(
            w,
            "inst-norma",
            "Norma de producto",
            "IEC 60751, IEC 60584-1, ISO 20456…",
        )
        .into_any_element(),
        text(
            w,
            "inst-lrv",
            "LRV",
            &format!("Inicio del rango, en {}", unit.symbol()),
        )
        .into_any_element(),
        text(
            w,
            "inst-urv",
            "URV",
            &format!("Fin del rango, en {}", unit.symbol()),
        )
        .into_any_element(),
        text(
            w,
            "inst-exactitud",
            "Exactitud ±",
            "Según el interruptor: % del span o valor absoluto",
        )
        .into_any_element(),
        {
            let this = this.clone();
            Switch::new("inst-span", w.form.accuracy_span)
                .label("Exactitud en % del span (URV − LRV)")
                .on_change(move |v, _, cx| {
                    this.update(cx, |w, cx| {
                        w.form.accuracy_span = v;
                        cx.notify();
                    })
                })
                .into_any_element()
        },
        text(
            w,
            "inst-resolucion",
            "Resolución",
            &format!("Mínimo cambio que muestra, en {}", unit.symbol()),
        )
        .into_any_element(),
        text(
            w,
            "inst-respuesta",
            "Tiempo de respuesta T90 (s)",
            "Hasta el 90 % de un escalón",
        )
        .into_any_element(),
    ];
    if variable == SensorKind::Temperature {
        let none = |w: &mut PlantWindow, _| w.form.rtd = None;
        sheet.push(
            fact("Clase RTD", "Solo Pt100 y Pt1000 (IEC 60751)".into(), cx).into_any_element(),
        );
        sheet.push(
            div()
                .flex()
                .gap_1()
                .child(select(
                    "inst-rtd",
                    &RtdClass::ALL,
                    |c| c.label().into(),
                    w.form.rtd,
                    &this,
                    |w, c| w.form.rtd = Some(c),
                ))
                .child(
                    Button::new("inst-sin-rtd", "No es RTD")
                        .variant(ButtonVariant::Ghost)
                        .disabled(w.form.rtd.is_none())
                        .on_click(act_cx(&this, move |w, _| none(w, ()))),
                )
                .into_any_element(),
        );
    }
    sheet.extend([
        section("Señal y comunicación", cx).into_any_element(),
        select(
            "inst-senal",
            &Signal::ALL,
            |s| s.label().into(),
            w.form.signal,
            &this,
            |w, s| w.form.signal = Some(s),
        )
        .into_any_element(),
        section("Instalación", cx).into_any_element(),
        text(
            w,
            "inst-ip",
            "Grado de protección",
            "IEC 60529, por ejemplo IP67",
        )
        .into_any_element(),
        text(
            w,
            "inst-mojadas",
            "Partes mojadas",
            "Material en contacto con el producto",
        )
        .into_any_element(),
        text(
            w,
            "inst-conexion",
            "Conexión a proceso",
            "Tri-Clamp DIN 32676, rosca NPT…",
        )
        .into_any_element(),
    ]);
    if let Some(t) = editing {
        sheet.push(
            fact(
                "Exactitud real",
                format!(
                    "± {:.3} {} en el peor punto del rango",
                    t.accuracy_abs(),
                    unit.symbol()
                ),
                cx,
            )
            .into_any_element(),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap_2()
        .children(list(w, plant, &this, cx))
        .children(sheet)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .child(
                    Button::new("inst-guardar", "Guardar instrumento")
                        .variant(ButtonVariant::Primary)
                        .disabled(!can_edit)
                        .on_click(act_cx(&this, |w, cx| w.save_instrument(cx))),
                )
                .child(
                    Button::new("inst-nuevo", "Nuevo")
                        .variant(ButtonVariant::Outline)
                        .on_click(act_cx(&this, |w, cx| w.pick_instrument(None, cx))),
                )
                .child(
                    Button::new("inst-duplicar", "Duplicar")
                        .variant(ButtonVariant::Outline)
                        .disabled(w.form.instrument.is_none())
                        .on_click(act_cx(&this, |w, cx| w.duplicate_instrument(cx))),
                )
                .child(
                    Button::new("inst-borrar", "Borrar")
                        .variant(ButtonVariant::Danger)
                        .disabled(!can_edit || w.form.instrument.is_none())
                        .on_click(act_cx(&this, |w, cx| w.remove_instrument(cx))),
                ),
        )
}
