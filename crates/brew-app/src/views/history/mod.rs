//! Pestaña «Historial» (ADR 0009): corridas guardadas con filtros, el detalle con su reporte,
//! la comparación de dos o más (diferencias y, entre escenarios de experimento, la diferencia
//! con su IC 95 %), la tendencia de los tags superpuesta y la exportación a CSV.

mod compare;
mod trend;

use brew_core::Plant;
use brew_db::history::{RunKind, RunRow};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, SegmentedControl},
    feedback::{Callout, EmptyState},
    primitives::{IconName, Severity},
    tables::Table,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::{act_cx, form};

fn when(ms: i64) -> String {
    jiff::Timestamp::from_millisecond(ms)
        .map(|t| t.strftime("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default()
}

fn segmented(
    id: &'static str,
    selected: &'static str,
    options: &[(&'static str, &'static str)],
    this: &Entity<PlantWindow>,
    set: fn(&mut PlantWindow, &str),
) -> SegmentedControl {
    let this = this.clone();
    options
        .iter()
        .fold(SegmentedControl::new(id, selected), |s, (v, l)| {
            s.segment(*v, *l, None)
        })
        .on_change(move |v, _, cx| {
            let v = v.to_string();
            this.update(cx, |w, cx| {
                set(w, &v);
                w.history_reload();
                cx.notify();
            });
        })
}

fn filters(w: &PlantWindow, this: &Entity<PlantWindow>) -> impl IntoElement {
    let ui = &w.history_ui;
    let kind = match ui.kind {
        None => "todas",
        Some(RunKind::Interactive) => "interactivas",
        Some(RunKind::Experiment) => "experimentos",
    };
    let days = match ui.days {
        1 => "1",
        7 => "7",
        30 => "30",
        _ => "0",
    };
    let zoom = ["todo", "hora", "10min"][usize::from(ui.zoom.min(2))];
    div()
        .flex()
        .flex_wrap()
        .gap_2()
        .child(segmented(
            "hist-tipo",
            kind,
            &[
                ("todas", "Todas"),
                ("interactivas", "Interactivas"),
                ("experimentos", "Experimentos"),
            ],
            this,
            |w, v| {
                w.history_ui.kind = match v {
                    "interactivas" => Some(RunKind::Interactive),
                    "experimentos" => Some(RunKind::Experiment),
                    _ => None,
                }
            },
        ))
        .child(segmented(
            "hist-dias",
            days,
            &[
                ("0", "Todo"),
                ("1", "Hoy"),
                ("7", "7 días"),
                ("30", "30 días"),
            ],
            this,
            |w, v| w.history_ui.days = v.parse().unwrap_or(0),
        ))
        .child(segmented(
            "hist-zoom",
            zoom,
            &[
                ("todo", "Toda la corrida"),
                ("hora", "Primera hora"),
                ("10min", "Primeros 10 min"),
            ],
            this,
            |w, v| {
                w.history_ui.zoom = match v {
                    "hora" => 1,
                    "10min" => 2,
                    _ => 0,
                }
            },
        ))
        .child(crate::views::rules::menu(
            "hist-escenario",
            ui.scenario
                .clone()
                .unwrap_or_else(|| "Todos los escenarios".into()),
            std::iter::once((None, "Todos los escenarios".to_string())).chain(
                scenarios(&ui.runs)
                    .into_iter()
                    .map(|s| (Some(s.clone()), s)),
            ),
            true,
            this,
            |w, s, _| {
                w.history_ui.scenario = s;
                w.history_reload();
            },
        ))
}

fn scenarios(runs: &[RunRow]) -> Vec<String> {
    let mut out: Vec<String> = runs.iter().map(|r| r.info.scenario.clone()).collect();
    out.sort();
    out.dedup();
    out
}

fn runs_table(w: &PlantWindow, this: &Entity<PlantWindow>) -> AnyElement {
    let ui = &w.history_ui;
    let head = vec![
        "",
        "Inicio",
        "Tipo",
        "Escenario",
        "Réplica",
        "Semilla",
        "Simulado",
        "Versión",
    ];
    ui.runs
        .iter()
        .take(200)
        .fold(Table::new(head), |t, r| {
            let i = &r.info;
            let on = ui.picked.contains(&i.id);
            let ids: Vec<String> = match &i.experiment_run_id {
                Some(g) => ui
                    .runs
                    .iter()
                    .filter(|x| x.info.experiment_run_id.as_ref() == Some(g))
                    .map(|x| x.info.id.clone())
                    .collect(),
                None => vec![i.id.clone()],
            };
            let pick = Button::new(
                format!("hist-elegir-{}", i.id),
                if on { "Elegida" } else { "Elegir" },
            )
            .variant(if on {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .on_click(act_cx(this, move |w, _| w.history_pick(ids.clone())));
            let ended = if r.ended_ms.is_some() {
                ""
            } else {
                " (abierta)"
            };
            t.row(vec![
                div().child(pick),
                div().child(when(i.started_ms)),
                div().child(format!("{}{ended}", i.kind.code())),
                div().child(i.scenario.clone()),
                div().child(i.replica.map_or("—".into(), |k| k.to_string())),
                div().child(i.seed.to_string()),
                div().child(crate::views::format::duration(r.sim_s)),
                div().child(i.engine.clone()),
            ])
        })
        .into_any_element()
}

fn tag_chips(w: &PlantWindow, this: &Entity<PlantWindow>) -> impl IntoElement {
    let ui = &w.history_ui;
    div()
        .flex()
        .flex_wrap()
        .gap_1()
        .children(ui.available.iter().map(|t| {
            let on = ui.tags.contains(t);
            let tag = t.clone();
            Button::new(format!("hist-tag-{t}"), t.clone())
                .variant(if on {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(act_cx(this, move |w, _| w.history_tag(tag.clone())))
        }))
}

pub fn history_page(
    w: &PlantWindow,
    _plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let muted = cx.theme().colors.fg_muted;
    let ui = &w.history_ui;
    let mut body: Vec<AnyElement> = Vec::new();
    if w.db.is_none() {
        body.push(
            Callout::new(Severity::Warning)
                .title("Este proyecto es un archivo suelto, sin base")
                .child(format!(
                    "Lo grabado espera en memoria ({} lotes{}). Guárdalo en la base del espacio \
                     de trabajo para conservar el historial.",
                    w.history.pending.len(),
                    if w.history.dropped > 0 {
                        format!(", {} no cupieron", w.history.dropped)
                    } else {
                        String::new()
                    }
                ))
                .child(
                    Button::new("hist-a-base", "Guardar en la base")
                        .icon(IconName::Save)
                        .on_click(act_cx(this, |w, _| w.history_to_base())),
                )
                .into_any_element(),
        );
    }
    body.push(filters(w, this).into_any_element());
    if ui.runs.is_empty() {
        body.push(
            EmptyState::new("hist-vacio", IconName::History, "Aún no hay corridas guardadas")
                .body(
                    "Corre la simulación o un experimento: cada corrida guarda sus lecturas \
                     reducidas, estados, eventos y alarmas, y su reporte de estadísticas al cerrar.",
                )
                .into_any_element(),
        );
    } else {
        body.push(
            form::section(
                "Corridas",
                "Elige una para ver su detalle; dos o más para compararlas.",
                cx,
            )
            .child(runs_table(w, this))
            .into_any_element(),
        );
    }
    let picked: Vec<&RunRow> = ui
        .picked
        .iter()
        .filter_map(|id| ui.runs.iter().find(|r| &r.info.id == id))
        .collect();
    if let Some(first) = picked.first() {
        let id = first.info.id.clone();
        let export = Button::new("hist-exportar", "Exportar CSV")
            .icon(IconName::Download)
            .variant(ButtonVariant::Secondary)
            .on_click(act_cx(this, move |w, _| {
                w.status = Some(w.history_export(&id))
            }));
        let title = if picked.len() > 1 {
            "Comparación"
        } else {
            "Detalle"
        };
        body.push(
            form::section(
                title,
                "Reporte de estadísticas al cierre y valores de la réplica.",
                cx,
            )
            .child(div().flex().gap_2().child(export))
            .child(compare::table(&picked))
            .children(compare::scenarios(&picked))
            .into_any_element(),
        );
        let series: Vec<(String, &brew_db::history::Trend)> = ui
            .trends
            .iter()
            .map(|(run, tag, t)| (format!("{tag} · {run}"), t))
            .collect();
        body.push(
            form::section(
                "Tendencia",
                "Tiempo simulado desde el inicio de cada corrida.",
                cx,
            )
            .child(tag_chips(w, this))
            .child(trend::chart(&series))
            .into_any_element(),
        );
    }
    body.push(
        div()
            .text_xs()
            .text_color(muted)
            .child(format!(
                "Base: {} MiB. La retención y la banda muerta están en Configuración › Simulación › Historial.",
                crate::views::format::number(ui.size_bytes as f64 / 1_048_576.0)
            ))
            .into_any_element(),
    );
    let refresh = Button::new("hist-actualizar", "Actualizar")
        .icon(IconName::History)
        .variant(ButtonVariant::Ghost)
        .on_click(act_cx(this, |w, _| w.history_reload()))
        .into_any_element();
    form::page(
        "doc-historial",
        "Historial".into(),
        "Corridas guardadas, comparación y tendencias",
        vec![refresh],
        body,
        cx,
    )
}
