//! Partes de la vista del sensor que también usan otras vistas: calidad de la lectura, montaje,
//! tendencia con líneas de alarma y estadística, alarmas con su estado ISA-18.2 y quién lo usa.

use brew_core::alert::AlertSource;
use brew_core::{Command, Plant, Sensor};
use ely_gpui_component::charts::{LineChart, Series};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::Badge,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::theme::severity_tone;
use crate::views::{act, act_cx, form};

/// Si la lectura es confiable y por qué (NE 107 y la falla simulada).
pub fn quality(plant: &Plant, s: &Sensor) -> (bool, String) {
    let d = plant.diagnosis(&s.id);
    let mut why = format!("NE 107 {}: {}", d.status.code(), d.status.meaning());
    if let Some(f) = s.fault {
        why.push_str(&format!(" · falla simulada: {}", f.label().to_lowercase()));
    }
    if !plant.readings().contains_key(&s.id) {
        why.push_str(" · sin lectura en el último paso");
    }
    (
        d.status.reliable() && plant.readings().contains_key(&s.id),
        why,
    )
}

/// «En TK-101» o «En la tubería l-003 (P-101 → TK-102), al 50 %».
pub fn mount(plant: &Plant, s: &Sensor) -> String {
    let p = &plant.project;
    let tag = |id| p.equipment(id).map_or("—".to_string(), |e| e.tag.clone());
    match &s.pipe {
        Some(m) => match p.connections.iter().find(|c| c.id == m.connection_id) {
            Some(c) => format!(
                "En la tubería {} ({} → {}), al {:.0} %",
                c.id,
                tag(&c.from.element_id),
                tag(&c.to.element_id),
                m.at_pct
            ),
            None => format!("En la tubería {} (ya no existe)", m.connection_id),
        },
        None => format!("En {}", tag(&s.equipment_id)),
    }
}

/// Mínimo, máximo, media y desviación estándar.
fn stats(values: &[f64]) -> Option<(f64, f64, f64, f64)> {
    if values.is_empty() {
        return None;
    }
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    let (lo, hi) = values
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    Some((lo, hi, mean, var.sqrt()))
}

/// Tendencia de la ventana visible en la unidad de visualización, con una línea por límite de
/// alarma y otra donde se despeja (límite menos la banda muerta), y su estadística.
pub fn trend(w: &PlantWindow, plant: &Plant, s: &Sensor, cx: &App) -> AnyElement {
    let muted = cx.theme().colors.fg_muted;
    let values: Vec<f64> = w
        .sim
        .trends
        .get(&s.id)
        .map(|t| {
            t.iter()
                .map(|v| plant.shown(s, *v))
                .filter(|v| v.is_finite())
                .collect()
        })
        .unwrap_or_default();
    let unit = plant.unit_of(s).symbol();
    let mut out = form::section(
        "Tendencia",
        "Ventana visible de la simulación; líneas punteadas: límites y su banda muerta.",
        cx,
    );
    if values.len() < 2 {
        return out
            .child(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child("Inicia la simulación para ver la tendencia."),
            )
            .into_any_element();
    }
    let n = values.len();
    let labels = (0..n).map(|i| format!("{}", i as i64 + 1 - n as i64));
    let mut chart = LineChart::new(format!("tendencia-sensor-{}", s.id), labels)
        .series(Series::new(s.tag.clone(), values.clone()));
    for a in &s.alarms {
        let limit = plant.shown(s, a.value);
        let clear = plant.shown(
            s,
            if a.limit.is_high() {
                a.value - a.deadband
            } else {
                a.value + a.deadband
            },
        );
        chart = chart.rule(limit, a.limit.code());
        if a.deadband > 0.0 && clear.is_finite() {
            chart = chart.rule(clear, format!("{} − banda", a.limit.code()));
        }
    }
    if let Some((lo, hi, mean, sd)) = stats(&values) {
        out = out.child(div().text_sm().child(format!(
            "Mín {lo:.2} · máx {hi:.2} · media {mean:.2} · σ {sd:.3} {unit} · {n} lecturas"
        )));
    }
    out.child(
        div()
            .w_full()
            .h(px(220.0))
            .child(chart.w_full().h(px(220.0))),
    )
    .into_any_element()
}

/// Alarmas del sensor con su estado ISA-18.2 y el botón para reconocer; también las de
/// diagnóstico abiertas.
pub fn alarms(plant: &Plant, s: &Sensor, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let muted = cx.theme().colors.fg_muted;
    let open: Vec<_> = plant
        .alerts()
        .all()
        .iter()
        .filter(|a| a.sensor_id == s.id && a.state.is_open())
        .collect();
    let rows = s.alarms.iter().map(|a| {
        let alert = open
            .iter()
            .find(|x| matches!(x.source, AlertSource::Alarm { limit, .. } if limit == a.limit));
        let state = alert.map_or("Normal", |x| x.state.label());
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .text_sm()
            .child(Badge::new(a.limit.code()).tone(severity_tone(a.severity())))
            .child(format!(
                "{} {} · prioridad {} · {}",
                if a.limit.is_high() { ">" } else { "<" },
                plant.format_value(s, a.value),
                a.priority.label().to_lowercase(),
                a.mode.label().to_lowercase()
            ))
            .child(Badge::new(state))
            .children(
                alert
                    .filter(|x| x.state.needs_ack())
                    .map(|x| ack(x.id.clone(), this)),
            )
            .into_any_element()
    });
    let diagnostics = open
        .iter()
        .filter(|x| matches!(x.source, AlertSource::Diagnostic(_)))
        .map(|x| {
            div()
                .flex()
                .gap_2()
                .items_center()
                .text_sm()
                .child(Badge::new(x.source.code()).tone(severity_tone(x.severity)))
                .child(Badge::new(x.state.label()))
                .children(x.state.needs_ack().then(|| ack(x.id.clone(), this)))
                .into_any_element()
        });
    let id = s.id.clone();
    form::section("Alarmas ISA-18.2", "", cx)
        .children(rows)
        .children(diagnostics)
        .children(s.alarms.is_empty().then(|| {
            div()
                .text_sm()
                .text_color(muted)
                .child("Sin alarmas de proceso.")
        }))
        .child(
            div().child(
                Button::new("sensor-editar-alarmas", "Editar alarmas")
                    .variant(ButtonVariant::Outline)
                    .on_click(act_cx(this, move |w, cx| w.open_alarms(id.clone(), cx))),
            ),
        )
        .into_any_element()
}

fn ack(alert_id: brew_core::ElementId, this: &Entity<PlantWindow>) -> Button {
    Button::new(format!("reconocer-sensor-{alert_id}"), "Reconocer")
        .variant(ButtonVariant::Ghost)
        .on_click(act(this, move |w| {
            w.run(Command::AcknowledgeAlert {
                alert_id: alert_id.clone(),
            })
        }))
}

/// Interbloqueos y secuencias que leen el sensor, con su enlace.
pub fn usage(plant: &Plant, s: &Sensor, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let p = &plant.project;
    let interlocks = p.interlocks_using(&s.id).into_iter().map(|il| {
        let id = il.id.clone();
        Button::new(
            format!("uso-il-{}", il.id),
            format!("Interbloqueo {} · {}", il.id, il.description),
        )
        .variant(ButtonVariant::Ghost)
        .on_click(act_cx(this, move |w, cx| {
            w.open_interlock(Some(id.clone()), cx)
        }))
        .into_any_element()
    });
    let sequences = p.sequences_using(&s.id).into_iter().map(|(q, steps)| {
        let id = q.id.clone();
        Button::new(
            format!("uso-sec-{}", q.id),
            format!("Secuencia «{}» · {}", q.name, steps.join(", ")),
        )
        .variant(ButtonVariant::Ghost)
        .on_click(act_cx(this, move |w, cx| {
            w.open_sequence_editor(Some(id.clone()), cx)
        }))
        .into_any_element()
    });
    let rows: Vec<AnyElement> = interlocks.chain(sequences).collect();
    let empty = rows.is_empty().then(|| {
        div()
            .text_sm()
            .text_color(cx.theme().colors.fg_muted)
            .child("Ningún interbloqueo ni secuencia lo usa.")
    });
    form::section(
        "Lo usan",
        "Mientras algo lo use, no se puede quitar el sensor ni su tubería.",
        cx,
    )
    .children(rows)
    .children(empty)
    .into_any_element()
}
