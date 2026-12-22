//! Detalle y comparación: el reporte de la corrida, y con dos o más una tabla de diferencias;
//! si son réplicas de dos corridas de experimento, la diferencia de medias con su IC 95 %.

use std::collections::BTreeMap;

use brew_core::Project;
use brew_core::history::Difference;
use brew_db::history::RunRow;
use ely_gpui_component::{
    data_display::{Badge, Tone},
    tables::Table,
};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};

use crate::views::format::number as num;

type Measures = BTreeMap<String, (String, String, Vec<Option<f64>>)>;

/// Medidas de las corridas: clave → (etiqueta, unidad, valor por corrida).
fn measures(p: Option<&Project>, runs: &[&RunRow]) -> Measures {
    let mut out = Measures::new();
    for (i, r) in runs.iter().enumerate() {
        let lines = r
            .report
            .iter()
            .map(|l| {
                (
                    l.key.clone(),
                    format!(
                        "{} · {} · {}",
                        l.category,
                        match p {
                            Some(p) if l.category == "Recursos" => {
                                crate::views::statistics::words::named(p, &l.subject)
                            }
                            _ => l.subject.clone(),
                        },
                        l.metric
                    ),
                    l.unit.clone(),
                    Some(l.value),
                )
            })
            .chain(
                r.values
                    .iter()
                    .map(|(label, v)| (format!("exp/{label}"), label.clone(), String::new(), *v)),
            );
        for (key, label, unit, v) in lines {
            let e = out
                .entry(key)
                .or_insert_with(|| (label, unit, vec![None; runs.len()]));
            e.2[i] = v;
        }
    }
    out
}

pub(super) fn table(p: Option<&Project>, runs: &[&RunRow]) -> AnyElement {
    let m = measures(p, runs);
    if m.is_empty() {
        return div()
            .text_sm()
            .child(
                "Sin reporte de estadísticas: la corrida sigue en curso, se interrumpió antes de \
                 cerrar o es una réplica sin variables.",
            )
            .into_any_element();
    }
    let mut head = vec!["Medida".to_string()];
    head.extend(runs.iter().map(|r| super::runs::run_label(r)));
    if runs.len() > 1 {
        head.push("Diferencia (última − primera)".into());
    }
    m.values()
        .take(400)
        .fold(Table::new(head), |t, (label, unit, vals)| {
            let show = |v: f64| crate::views::format::value(v, unit);
            let mut cells = vec![label.clone()];
            cells.extend(vals.iter().map(|v| v.map_or("—".into(), show)));
            if runs.len() > 1 {
                cells.push(
                    match (
                        vals.first().copied().flatten(),
                        vals.last().copied().flatten(),
                    ) {
                        (Some(a), Some(b)) => show(b - a),
                        _ => "—".into(),
                    },
                );
            }
            t.row(cells.into_iter().map(|c| div().child(c)))
        })
        .into_any_element()
}

/// Con réplicas de dos corridas de experimento: diferencia de medias por variable.
pub(super) fn scenarios(runs: &[&RunRow]) -> Option<AnyElement> {
    let mut groups: Vec<(String, Vec<&RunRow>)> = Vec::new();
    for r in runs {
        let Some(g) = &r.info.experiment_run_id else {
            continue;
        };
        match groups.iter_mut().find(|(k, _)| k == g) {
            Some((_, v)) => v.push(r),
            None => groups.push((g.clone(), vec![r])),
        }
    }
    let [(_, a), (_, b), ..] = groups.as_slice() else {
        return None;
    };
    let name = |g: &[&RunRow]| {
        format!(
            "{} ({})",
            g[0].info.scenario,
            crate::views::format::moment(g[0].info.started_ms as f64)
        )
    };
    let labels: Vec<String> = a[0].values.iter().map(|(l, _)| l.clone()).collect();
    let col = |g: &[&RunRow], label: &str| -> Vec<f64> {
        g.iter()
            .filter_map(|r| {
                r.values
                    .iter()
                    .find(|(l, _)| l == label)
                    .and_then(|(_, v)| *v)
            })
            .collect()
    };
    let head = vec![
        "Variable".to_string(),
        format!("Media A: {}", name(a)),
        format!("Media B: {}", name(b)),
        "Diferencia (B − A)".into(),
        "IC 95 % ±".into(),
        "¿Es una diferencia real?".into(),
    ];
    let t = labels.iter().fold(Table::new(head), |t, label| {
        let (xa, xb) = (col(a, label), col(b, label));
        let mean = |x: &[f64]| brew_core::experiment::Summary::of(x).mean;
        let d = Difference::of(&xa, &xb);
        let verdict = match d {
            Some(d) if d.significant() => {
                Badge::new("Sí: el IC no incluye el cero").tone(Tone::Success)
            }
            Some(d) if d.half_width.is_finite() => {
                Badge::new("No se distingue del azar").tone(Tone::Neutral)
            }
            _ => Badge::new("Faltan réplicas").tone(Tone::Warning),
        };
        t.row(vec![
            div().child(label.clone()),
            div().child(num(mean(&xa))),
            div().child(num(mean(&xb))),
            div().child(d.map_or("—".into(), |d| num(d.mean))),
            div().child(d.map_or("—".into(), |d| {
                if d.half_width.is_finite() {
                    num(d.half_width)
                } else {
                    "—".into()
                }
            })),
            div().child(verdict),
        ])
    });
    Some(t.into_any_element())
}
