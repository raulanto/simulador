//! La lista de corridas (estado con insignia, inicio local, tipo, escenario, réplica, duración,
//! semilla y versión), los nombres que se leen en tablas y gráficas, y los chips de tags.

use brew_core::Project;
use brew_db::history::{RunKind, RunRow};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    primitives::Tooltip,
    tables::Table,
};
use gpui::{
    AnyElement, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use crate::app::PlantWindow;
use crate::views::{act_cx, format};

/// «22/12/2026 17:05 · Base · réplica 3» para encabezados y leyendas.
pub(super) fn run_label(r: &RunRow) -> String {
    let i = &r.info;
    let mut s = format!("{} · {}", format::moment(i.started_ms as f64), i.scenario);
    if let Some(k) = i.replica {
        s.push_str(&format!(" · réplica {k}"));
    }
    s
}

/// «TT-101 Temperatura (°C)»: el tag con su variable y la unidad SI en que se guarda.
pub(super) fn tag_label(p: Option<&Project>, tag: &str) -> String {
    p.and_then(|p| p.sensors.iter().find(|s| s.tag == tag))
        .map_or(tag.to_string(), |s| {
            format!("{tag} {} ({})", s.kind.label(), s.kind.unit().symbol())
        })
}

fn state(w: &PlantWindow, r: &RunRow) -> Badge {
    match (r.ended_ms, r.interrupted) {
        (_, true) => Badge::new("Interrumpida").tone(Tone::Warning),
        (Some(_), _) => Badge::new("Terminada").tone(Tone::Success),
        (None, _) if w.history.recording() == Some(r.info.id.as_str()) => {
            Badge::new("En curso").tone(Tone::Info).dot()
        }
        (None, _) => Badge::new("Abierta").tone(Tone::Neutral),
    }
}

pub(super) fn table(w: &PlantWindow, this: &Entity<PlantWindow>) -> AnyElement {
    let ui = &w.history_ui;
    let head = vec![
        "",
        "Estado",
        "Inicio",
        "Tipo",
        "Escenario",
        "Réplica",
        "Duración",
        "Semilla",
        "Versión",
    ];
    ui.runs
        .iter()
        .take(200)
        .enumerate()
        .fold(Table::new(head), |t, (n, r)| {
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
            let kind = match i.kind {
                RunKind::Interactive => "Interactiva",
                RunKind::Experiment => "Experimento",
            };
            t.row(vec![
                div().child(pick).into_any_element(),
                div().child(state(w, r)).into_any_element(),
                div()
                    .id(("hist-inicio", n))
                    .tooltip(Tooltip::text(format!("Corrida {}", i.id)))
                    .child(format::moment(i.started_ms as f64))
                    .into_any_element(),
                div().child(kind).into_any_element(),
                div().child(i.scenario.clone()).into_any_element(),
                div()
                    .child(i.replica.map_or("—".into(), |k| k.to_string()))
                    .into_any_element(),
                div().child(format::duration(r.sim_s)).into_any_element(),
                div().child(i.seed.to_string()).into_any_element(),
                div().text_xs().child(i.engine.clone()).into_any_element(),
            ])
        })
        .into_any_element()
}

pub(super) fn tag_chips(
    w: &PlantWindow,
    this: &Entity<PlantWindow>,
    p: Option<&Project>,
) -> impl IntoElement {
    let ui = &w.history_ui;
    div()
        .flex()
        .flex_wrap()
        .gap_1()
        .children(ui.available.iter().map(|t| {
            let on = ui.tags.contains(t);
            let tag = t.clone();
            div()
                .id(format!("hist-tag-tip-{t}"))
                .tooltip(Tooltip::text(tag_label(p, t)))
                .child(
                    Button::new(format!("hist-tag-{t}"), t.clone())
                        .variant(if on {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .on_click(act_cx(this, move |w, _| w.history_tag(tag.clone()))),
                )
        }))
}
