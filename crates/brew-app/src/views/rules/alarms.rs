//! «Alarmas de <tag>»: una sección por límite (HH, H, L, LL) para activarlo, editarlo o
//! quitarlo, con prioridad, valor en la unidad de visualización, banda muerta, retardos, modo
//! con motivo, mensaje y acción del operador. El error de cada campo sale de `alarm_check`.

use brew_core::sensor::alarm_check;
use brew_core::{AlarmMode, Limit, Permission, Plant, Priority};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::menu;
use crate::app::PlantWindow;
use crate::app::alarm_edit::{ALARM_FIELDS, keys};
use crate::views::act_cx;
use crate::views::form::{self, Field, Submit, field};

const LABELS: [&str; 7] = [
    "Límite",
    "Banda muerta",
    "Retardo al activar",
    "Retardo al despejar",
    "Motivo del modo",
    "Mensaje al operador",
    "Acción del operador",
];
const HELP: [&str; 7] = [
    "Entre LRV y URV; LL < L < H < HH (ISA-18.2)",
    "Cuánto debe volver el valor para despejarse; menor que la separación con el límite vecino",
    "El límite debe seguir cruzado este tiempo para activarse",
    "El valor debe seguir despejado este tiempo para desactivarse",
    "Obligatorio si está suprimida o fuera de servicio; queda con tu usuario",
    "Lo que verá en la lista de alertas",
    "Qué debe hacer al verla (racionalización ISA-18.2)",
];

fn limit_name(l: Limit) -> &'static str {
    match l {
        Limit::HighHigh => "HH · muy alta",
        Limit::High => "H · alta",
        Limit::Low => "L · baja",
        Limit::LowLow => "LL · muy baja",
    }
}

pub fn alarm_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let can = plant.can(&w.user, Permission::EditAlarms);
    let Some(s) = w
        .form
        .rules
        .sensor
        .as_ref()
        .and_then(|id| plant.project.sensor(id))
    else {
        return div()
            .p_4()
            .child("El sensor ya no existe.")
            .into_any_element();
    };
    let draft = w.alarms_draft(cx);
    let problems = alarm_check::problems(s, &draft);
    let unit = plant.unit_of(s).symbol().to_string();
    let mut body = vec![
        form::section(
            "Sensor",
            "Valores en la unidad de visualización; el dominio guarda SI.",
            cx,
        )
        .child(form::fact("Tag", s.tag.clone(), cx))
        .child(form::fact(
            "Rango",
            format!(
                "{} a {}",
                plant.format_value(s, s.range.min),
                plant.format_value(s, s.range.max)
            ),
            cx,
        ))
        .into_any_element(),
    ];
    for limit in Limit::ALL {
        let at = draft.iter().position(|a| a.limit == limit);
        let toggle = Button::new(
            format!("alarma-{}", limit.code()),
            if at.is_some() { "Quitar" } else { "Agregar" },
        )
        .variant(if at.is_some() {
            ButtonVariant::Ghost
        } else {
            ButtonVariant::Outline
        })
        .disabled(!can)
        .on_click(act_cx(this, move |w, cx| w.toggle_alarm(limit, cx)));
        let mut section = form::section(limit_name(limit), "", cx).child(div().child(toggle));
        if let Some(i) = at {
            let a = &draft[i];
            let mine: Vec<(&str, String)> = problems
                .iter()
                .filter(|p| p.index == i)
                .map(|p| (p.field, p.text.clone()))
                .collect();
            let k = keys(limit);
            let units = [unit.as_str(), unit.as_str(), "s", "s", "", "", ""];
            let input = |n: usize| {
                let f = Field::new(k[n], ALARM_FIELDS[n], LABELS[n]).help(HELP[n]);
                field(w, &f, Some(units[n].to_string()), &mine, cx)
            };
            let priority = menu(
                format!("prioridad-{}", limit.code()),
                format!("Prioridad: {}", a.priority.label()),
                Priority::ALL
                    .iter()
                    .rev()
                    .map(|p| (*p, p.label().to_string())),
                can,
                this,
                move |w, p, _| {
                    if let Some(x) = w.form.rules.alarms.iter_mut().find(|x| x.limit == limit) {
                        x.priority = p;
                    }
                },
            );
            let mode = menu(
                format!("modo-alarma-{}", limit.code()),
                format!("Modo: {}", a.mode.label()),
                AlarmMode::ALL.iter().map(|m| (*m, m.label().to_string())),
                can,
                this,
                move |w, m, _| {
                    if let Some(x) = w.form.rules.alarms.iter_mut().find(|x| x.limit == limit) {
                        x.mode = m;
                    }
                },
            );
            section = section
                .child(div().flex().flex_wrap().gap_2().child(priority).child(mode))
                .child(
                    form::grid("alarma-valores")
                        .children((0..4).map(input))
                        .into_any_element(),
                )
                .children((a.mode != AlarmMode::InService).then(|| input(4)))
                .child(form::grid("alarma-textos").children((5..7).map(input)));
        }
        body.push(section.into_any_element());
    }
    body.push(
        form::section(
            "Diagnóstico",
            "Las alarmas de diagnóstico (NAMUR NE 107 F, C, S y M) salen del estado del \
             instrumento y su prioridad la fija la norma; no se editan aquí.",
            cx,
        )
        .into_any_element(),
    );
    let blocked = if can {
        problems.first().map(|p| {
            let code = draft.get(p.index).map_or("", |a| a.limit.code());
            format!("Falta corregir {code}, {}: {}", p.field, p.text)
        })
    } else {
        Some("Tu rol no tiene el permiso «Editar alarmas».".into())
    };
    form::sheet(
        "hoja-alarmas",
        format!("Alarmas de {}", s.tag),
        "Alarmas de proceso ISA-18.2 / IEC 62682 del sensor",
        body,
        Submit {
            label: "Guardar alarmas",
            run: |w, cx| w.save_alarms(cx),
            allowed: can,
            blocked,
            notice: w.status.clone(),
            extra: Vec::new(),
        },
        this,
        cx,
    )
}
