//! Ficha técnica de un tipo de instrumento en el diálogo de alta, con la estructura de IEC 61987:
//! identificación (ISA-5.1), medición (ISO 80000), señal e instalación. Cada dato cita su norma.

use brew_core::catalog::{RtdClass, Signal, isa};
use brew_core::{Permission, Plant, SensorKind};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::{FormField, Switch},
    overlays::Dialog,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::pick::select;
use crate::app::PlantWindow;
use crate::views::act_cx;
use crate::views::form::{self, Field, Submit, field};

const NAME: Field = Field::new("inst-nombre", "name", "Nombre")
    .required()
    .help("Modelo genérico, sin marca");
const FUNCTION: Field = Field::new("inst-funcion", "function", "Función ISA-5.1")
    .required()
    .help("Letras después de la variable: T transmisor, I indicador, E elemento, S interruptor; H y L modifican");
const PRINCIPLE: [Field; 2] = [
    Field::new("inst-principio", "", "Principio de medición")
        .help("Cómo convierte la variable en señal"),
    Field::new("inst-norma", "", "Norma de producto").help("IEC 60751, IEC 60584-1, ISO 20456…"),
];
const RANGE: [Field; 2] = [
    Field::new("inst-lrv", "range", "LRV")
        .required()
        .help("Inicio del rango de medición (IEC 61987)"),
    Field::new("inst-urv", "range", "URV")
        .required()
        .help("Fin del rango de medición (IEC 61987)"),
];
const ACCURACY: Field = Field::new("inst-exactitud", "accuracy", "Exactitud ±")
    .required()
    .help("En % del span (URV − LRV) o en la unidad de la variable, según el interruptor");
const RESOLUTION: Field = Field::new("inst-resolucion", "resolution", "Resolución")
    .required()
    .help("Mínimo cambio que muestra");
const RESPONSE: Field = Field::new("inst-respuesta", "response_s", "Tiempo de respuesta T90")
    .unit("s")
    .help("Hasta el 90 % de un escalón");
const INSTALL: [Field; 3] = [
    Field::new("inst-ip", "ip", "Grado de protección").help("IEC 60529, por ejemplo IP67"),
    Field::new("inst-mojadas", "", "Partes mojadas").help("Material en contacto con el producto"),
    Field::new("inst-conexion", "", "Conexión a proceso").help("Tri-Clamp DIN 32676, rosca NPT…"),
];

pub fn instrument_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Dialog {
    let p = &plant.project;
    let can_edit = plant.can(&w.user, Permission::EditPlan);
    let variable = w.form.variable.unwrap_or(SensorKind::Temperature);
    let unit = variable.unit();
    let editing = w.form.instrument.as_ref().and_then(|id| p.instrument(id));
    let used = editing.is_some_and(|t| {
        p.sensors
            .iter()
            .any(|s| s.instrument.as_ref() == Some(&t.id))
    });
    let problems = w
        .instrument_draft(cx)
        .map(|d| d.problems())
        .unwrap_or_default();
    let function = w.form.text("inst-funcion", cx).to_uppercase();
    let meaning = match isa::function_problem(&function) {
        None => format!(
            "Tag {}{function}-101: {} de {}",
            variable.letter(),
            isa::describe(&function),
            variable.label().to_lowercase()
        ),
        Some(_) => "Escribe las letras de función para ver el tag".into(),
    };
    let f = |fd: &Field, unit: Option<String>| field(w, fd, unit, &problems, cx).into_any_element();
    let sym = || Some(unit.symbol().to_string());
    let identity = form::section("Identificación (ISA-5.1)", &meaning, cx).child(
        form::grid("inst-id")
            .child(f(&NAME, None))
            .child(
                FormField::new("campo-inst-variable", "Variable medida")
                    .help("Primera letra del tag (ISA-5.1); define la unidad y el modelo del motor")
                    .child(
                        select(
                            "inst-variable",
                            &SensorKind::ALL,
                            |v| format!("{} ({})", v.label(), v.letter()),
                            Some(variable),
                            this,
                            |w, v| w.form.variable = Some(v),
                        )
                        .disabled(used),
                    ),
            )
            .child(f(&FUNCTION, None))
            .children(PRINCIPLE.iter().map(|fd| f(fd, None))),
    );
    let span = w.form.accuracy_span;
    let accuracy_unit = if span {
        "% del span".to_string()
    } else {
        unit.symbol().to_string()
    };
    let mut measure = form::section(
        "Medición (ISO 80000, IEC 61987)",
        &format!(
            "{} · unidad {} (UCUM «{}»)",
            variable.quantity(),
            unit.symbol(),
            unit.ucum()
        ),
        cx,
    )
    .child(
        form::grid("inst-medicion")
            .children(RANGE.iter().map(|fd| f(fd, sym())))
            .child(f(&ACCURACY, Some(accuracy_unit)))
            .child(f(&RESOLUTION, sym()))
            .child(f(&RESPONSE, None)),
    )
    .child({
        let this = this.clone();
        Switch::new("inst-span", span)
            .label("Exactitud en % del span (URV − LRV)")
            .on_change(move |v, _, cx| {
                this.update(cx, |w, cx| {
                    w.form.accuracy_span = v;
                    cx.notify();
                })
            })
    });
    if variable == SensorKind::Temperature {
        measure = measure.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .child("Clase RTD (solo Pt100 y Pt1000, IEC 60751)"),
                )
                .child(select(
                    "inst-rtd",
                    &RtdClass::ALL,
                    |c| c.label().into(),
                    w.form.rtd,
                    this,
                    |w, c| w.form.rtd = Some(c),
                ))
                .child(
                    Button::new("inst-sin-rtd", "No es RTD")
                        .variant(ButtonVariant::Ghost)
                        .disabled(w.form.rtd.is_none())
                        .on_click(act_cx(this, |w, _| w.form.rtd = None)),
                ),
        );
    }
    if let Some(t) = editing {
        measure = measure.child(form::fact(
            "Exactitud real",
            format!(
                "± {:.3} {} en el peor punto del rango",
                t.accuracy_abs(),
                unit.symbol()
            ),
            cx,
        ));
    }
    let body: Vec<AnyElement> = vec![
        identity.into_any_element(),
        measure.into_any_element(),
        form::section("Señal y comunicación", "", cx)
            .child(select(
                "inst-senal",
                &Signal::ALL,
                |s| s.label().into(),
                w.form.signal,
                this,
                |w, s| w.form.signal = Some(s),
            ))
            .into_any_element(),
        form::section("Instalación", "", cx)
            .child(form::grid("inst-instalacion").children(INSTALL.iter().map(|fd| f(fd, None))))
            .into_any_element(),
    ];
    let submit = Submit {
        label: if editing.is_some() {
            "Guardar instrumento"
        } else {
            "Crear instrumento"
        },
        run: |w, cx| w.save_instrument(cx),
        allowed: can_edit,
        blocked: if can_edit {
            problems
                .first()
                .map(|(_, p)| format!("Falta corregir: {p}"))
        } else {
            Some("Tu rol no puede editar el plano.".into())
        },
        notice: w.status.clone(),
        extra: if editing.is_some() {
            vec![
                ("Borrar", ButtonVariant::Danger, can_edit, |w, cx| {
                    w.remove_instrument(cx)
                }),
                ("Duplicar", ButtonVariant::Outline, true, |w, cx| {
                    w.duplicate_instrument(cx)
                }),
            ]
        } else {
            Vec::new()
        },
    };
    let title = editing.map_or("Nuevo instrumento".to_string(), |t| {
        format!("Ficha de «{}»", t.name)
    });
    let detail = if used {
        "Está montado: su variable y su función no cambian, porque definen el tag de los sensores."
    } else {
        "Lo que mide y cómo: los sensores que montes de este tipo toman su rango, resolución y ruido."
    };
    form::sheet("dlg-instrumento", title, detail, body, submit, this, cx)
}
