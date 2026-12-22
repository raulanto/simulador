//! Resultados de la corrida elegida (la última si no se elige otra): corridas anteriores con
//! «comparar con», una tarjeta por variable (media ± semiancho del IC 95 %, cambio contra la
//! otra corrida y aviso si la precisión es baja), la gráfica por réplica con la media y la banda
//! del IC o el histograma, y las tablas (`tables.rs`).

use brew_core::experiment::{Experiment, ExperimentRun, ResponseKind, Summary};
use brew_core::{ElementId, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, KpiCard, Statistic, Tone, TrendIndicator},
    feedback::EmptyState,
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use super::num;
use crate::app::PlantWindow;
use crate::views::rules::menu;
use crate::views::{act, form};

/// Lo que se puede dibujar (las gráficas de Ely piden valores finitos y acotados).
pub(super) fn drawable(v: f64) -> bool {
    v.is_finite() && v.abs() <= 1e30
}

/// Decimales que dejan ver la cifra sin ruido.
fn decimals(v: f64) -> usize {
    match v.abs() {
        a if a >= 100.0 => 1,
        a if a >= 1.0 => 3,
        _ => 4,
    }
}

/// Variables donde bajar es mejor (energía y tiempos).
fn down_is_good(k: &ResponseKind) -> bool {
    matches!(
        k,
        ResponseKind::EnergyKwh | ResponseKind::SequenceTime | ResponseKind::NodeBusy { .. }
    )
}

fn kpi(
    p: &brew_core::Project,
    run: &ExperimentRun,
    other: Option<&ExperimentRun>,
    i: usize,
    k: &ResponseKind,
    s: &Summary,
) -> AnyElement {
    let mut stat = Statistic::new(
        format!("exp-kpi-{}-{i}", run.id),
        k.label(p),
        if drawable(s.mean) { s.mean } else { 0.0 },
    )
    .decimals(decimals(s.mean));
    if s.n >= 2 {
        stat = stat.suffix(format!("± {}", num(s.half_width)));
    }
    let base = other
        .and_then(|o| {
            let j = o.experiment.responses.iter().position(|x| x == k)?;
            o.summary.get(j).filter(|b| b.n > 0 && b.mean != 0.0)
        })
        .map(|b| (s.mean - b.mean) / b.mean.abs())
        .filter(|c| c.is_finite());
    if let Some(change) = base {
        let t = TrendIndicator::new(change);
        stat = stat.trend(if down_is_good(k) { t.down_is_good() } else { t });
    }
    let caption = if s.n == 0 {
        "sin valores".to_string()
    } else {
        format!(
            "n = {} · σ = {} · {} a {}",
            s.n,
            num(s.sd),
            num(s.min),
            num(s.max)
        )
    };
    let warn = s.wide().then(|| {
        let more = s
            .replicas_for(0.1 * s.mean.abs())
            .map_or("corre más réplicas".to_string(), |n| {
                format!("unas {n} réplicas para ±10 %")
            });
        Badge::new(format!("Precisión baja · {more}")).tone(Tone::Warning)
    });
    div()
        .w(px(260.0))
        .flex()
        .flex_col()
        .gap_1()
        .child(KpiCard::new(stat).caption(caption))
        .children(warn)
        .into_any_element()
}

fn runs_line(
    w: &PlantWindow,
    runs: &[&ExperimentRun],
    run: &ExperimentRun,
    this: &Entity<PlantWindow>,
) -> impl IntoElement {
    let label = |r: &ExperimentRun| {
        format!(
            "{} · {} réplicas{}",
            r.at.strftime("%Y-%m-%d %H:%M"),
            r.values.len(),
            if r.cancelled { " · cancelada" } else { "" }
        )
    };
    let picks = runs.iter().map(|r| {
        let id = r.id.clone();
        Button::new(format!("exp-corrida-{}", r.id), label(r))
            .icon(if r.cancelled {
                IconName::Ban
            } else {
                IconName::History
            })
            .variant(if r.id == run.id {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            })
            .on_click(act(this, move |w| w.experiments.shown = Some(id.clone())))
    });
    let others: Vec<(Option<ElementId>, String)> =
        std::iter::once((None, "Sin comparar".to_string()))
            .chain(
                runs.iter()
                    .filter(|r| r.id != run.id)
                    .map(|r| (Some(r.id.clone()), label(r))),
            )
            .collect();
    let current = w
        .experiments
        .compare
        .as_ref()
        .and_then(|c| runs.iter().find(|r| &r.id == c))
        .map_or("nada".to_string(), |r| label(r));
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .children(picks)
        .children((others.len() > 1).then(|| {
            menu(
                "exp-comparar",
                format!("Comparar con: {current}"),
                others,
                true,
                this,
                |w, c, _| w.experiments.compare = c,
            )
        }))
}

pub fn results(
    w: &PlantWindow,
    plant: &Plant,
    d: &Experiment,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Vec<AnyElement> {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let runs: Vec<&ExperimentRun> = p.experiments.runs_of(&d.id).collect();
    let Some(run) = runs
        .iter()
        .find(|r| Some(&r.id) == w.experiments.shown.as_ref())
        .or(runs.first())
        .copied()
    else {
        return vec![
            form::section("Resultados", "", cx)
                .child(
                    EmptyState::new("exp-sin-corridas", IconName::ChartColumn, "Todavía no hay corridas")
                        .body("Ejecuta el experimento: aquí aparecerán la media de cada variable con su intervalo de confianza, la gráfica por réplica y las tablas."),
                )
                .into_any_element(),
        ];
    };
    let other = w
        .experiments
        .compare
        .as_ref()
        .and_then(|c| runs.iter().find(|r| &r.id == c && r.id != run.id))
        .copied();
    let head = form::section(
        "Resultados",
        "Media ± semiancho: con 95 % de confianza la media verdadera cae ahí. Las semillas quedan \
         guardadas: cada réplica se repite igual.",
        cx,
    )
    .child(runs_line(w, &runs, run, this))
    .child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .text_xs()
                    .text_color(colors.fg_muted)
                    .child(format!(
                        "Corrida {} · versión {} · {}",
                        run.id,
                        run.engine,
                        run.experiment.seeds.label()
                    )),
            )
            .child(
                Button::new("exp-csv", "Exportar CSV")
                    .icon(IconName::Download)
                    .variant(ButtonVariant::Ghost)
                    .on_click(act(this, |w| w.export_experiment_csv())),
            ),
    )
    .child(
        div().flex().flex_wrap().gap_3().children(
            run.experiment
                .responses
                .iter()
                .zip(&run.summary)
                .enumerate()
                .map(|(i, (k, s))| kpi(p, run, other, i, k, s)),
        ),
    )
    .children(other.map(|o| {
        div().text_xs().text_color(colors.fg_muted).child(format!(
            "Las flechas comparan contra la corrida del {}.",
            o.at.strftime("%Y-%m-%d %H:%M")
        ))
    }));
    vec![
        head.into_any_element(),
        form::section("Gráfica", "", cx)
            .child(super::chart::chart(w, p, run, this))
            .into_any_element(),
        super::tables::tables(w, p, run, this, cx),
    ]
}
