//! Corrida y resultados de un experimento: Ejecutar o Cancelar con su avance, y de la corrida
//! elegida (la última si no se elige otra) el resumen por variable (n, media, desviación,
//! IC 95 %, mínimo y máximo, con aviso si el intervalo es ancho) y la tabla por réplica.

use brew_core::experiment::{Experiment, ExperimentRun, Summary};
use brew_core::{Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    motion::ProgressBar,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Div, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::views::form;
use crate::views::{act, act_cx};

/// Cifras con 4 significativas, sin notación rara para lo común.
fn num(v: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let a = v.abs();
    if a != 0.0 && !(0.001..1e6).contains(&a) {
        format!("{v:.3e}")
    } else if a >= 100.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.4}")
    }
}

fn row(cells: Vec<String>, head: bool, cx: &App) -> Div {
    let colors = &cx.theme().colors;
    let mut d = div()
        .flex()
        .gap_2()
        .text_sm()
        .py_1()
        .border_b_1()
        .border_color(colors.border);
    if head {
        d = d.text_color(colors.fg_muted);
    }
    cells.into_iter().enumerate().fold(d, |d, (i, c)| {
        d.child(if i == 0 {
            div().w(px(220.0)).flex_none().truncate().child(c)
        } else {
            div().w(px(96.0)).flex_none().child(c)
        })
    })
}

pub fn run_section(
    w: &PlantWindow,
    plant: &Plant,
    d: &Experiment,
    why: &[String],
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let can = plant.can(&w.user, Permission::OperateEquipment)
        && plant.can(&w.user, Permission::EditRules);
    let job = w.experiments.job.as_ref();
    let mine = job.is_some_and(|j| j.experiment.id == d.id);
    let section = form::section(
        "Corrida",
        "Ejecutar guarda la definición y corre las réplicas en hilos aparte; la ventana sigue \
         libre. La simulación de la ventana no se toca.",
        cx,
    );
    let section = match job {
        Some(j) => {
            let done = j.done();
            let total = j.experiment.replications as usize;
            section
                .child(div().text_sm().child(format!(
                    "«{}»: {done} de {total} réplicas en {} hilos{}",
                    j.experiment.name,
                    j.workers,
                    if j.failed.is_empty() {
                        String::new()
                    } else {
                        format!(" · {} con error", j.failed.len())
                    }
                )))
                .child(ProgressBar::new(
                    "exp-avance",
                    done as f32 / total.max(1) as f32,
                ))
                .child(
                    Button::new("exp-cancelar", "Cancelar")
                        .variant(ButtonVariant::Danger)
                        .on_click(act(this, |w| w.cancel_experiment())),
                )
                .children((!mine).then(|| {
                    div()
                        .text_xs()
                        .text_color(colors.fg_muted)
                        .child("Corre otro experimento; este espera a que termine.")
                }))
        }
        None => section.child(
            Button::new(
                "exp-ejecutar",
                format!("Ejecutar {} réplicas", d.replications),
            )
            .variant(ButtonVariant::Primary)
            .disabled(!can || !why.is_empty())
            .on_click(act_cx(this, |w, cx| w.run_draft(cx))),
        ),
    };
    section
        .children(
            why.iter()
                .map(|m| div().text_sm().text_color(colors.warning).child(m.clone())),
        )
        .children(w.status.clone().map(|s| div().text_sm().child(s)))
        .into_any_element()
}

fn summary_rows(plant: &Plant, run: &ExperimentRun, cx: &App) -> impl Iterator<Item = AnyElement> {
    let p = &plant.project;
    let head = row(
        [
            "Variable",
            "n",
            "Media",
            "Desviación",
            "IC 95 % ±",
            "Mínimo",
            "Máximo",
        ]
        .map(String::from)
        .to_vec(),
        true,
        cx,
    )
    .into_any_element();
    let body = run
        .experiment
        .responses
        .iter()
        .zip(&run.summary)
        .map(|(r, s): (_, &Summary)| {
            let cells = vec![
                r.label(p),
                s.n.to_string(),
                num(s.mean),
                num(s.sd),
                num(s.half_width),
                num(s.min),
                num(s.max),
            ];
            let warn = s.wide().then(|| {
                let more = s
                    .replicas_for(0.1 * s.mean.abs())
                    .map_or(String::new(), |n| format!(": unas {n} réplicas"));
                Badge::new(format!("IC ancho, corre más{more}")).tone(Tone::Warning)
            });
            row(cells, false, cx).children(warn).into_any_element()
        })
        .collect::<Vec<_>>();
    std::iter::once(head).chain(body)
}

fn replica_rows(plant: &Plant, run: &ExperimentRun, cx: &App) -> Vec<AnyElement> {
    let p = &plant.project;
    let mut head = vec!["Réplica · semilla".to_string()];
    head.extend(run.experiment.responses.iter().map(|r| r.label(p)));
    let mut out = vec![row(head, true, cx).into_any_element()];
    out.extend(run.values.iter().enumerate().map(|(k, vals)| {
        let mut cells = vec![format!(
            "{} · {}",
            k + 1,
            run.seeds.get(k).copied().unwrap_or_default()
        )];
        cells.extend(vals.iter().map(|v| v.map_or("—".into(), num)));
        row(cells, false, cx).into_any_element()
    }));
    out
}

pub fn results(
    w: &PlantWindow,
    plant: &Plant,
    d: &Experiment,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Vec<AnyElement> {
    let colors = &cx.theme().colors;
    let ex = &plant.project.experiments;
    let runs: Vec<&ExperimentRun> = ex.runs_of(&d.id).collect();
    let Some(run) = runs
        .iter()
        .find(|r| Some(&r.id) == w.experiments.shown.as_ref())
        .or(runs.first())
        .copied()
    else {
        return vec![
            form::section("Resultados", "", cx)
                .child(
                    div()
                        .text_sm()
                        .text_color(colors.fg_muted)
                        .child("Todavía no hay corridas de este experimento."),
                )
                .into_any_element(),
        ];
    };
    let picker = div()
        .flex()
        .flex_wrap()
        .gap_2()
        .children(runs.iter().map(|r| {
            let id = r.id.clone();
            let at = r.at.strftime("%Y-%m-%d %H:%M").to_string();
            Button::new(
                format!("exp-corrida-{}", r.id),
                format!(
                    "{at} · {} réplicas{}",
                    r.values.len(),
                    if r.cancelled { " · cancelada" } else { "" }
                ),
            )
            .variant(if r.id == run.id {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            })
            .on_click(act(this, move |w| w.experiments.shown = Some(id.clone())))
        }));
    let head = form::section(
        "Resultados",
        "Media ± semiancho: con 95 % de confianza la media verdadera cae ahí. Semillas \
         guardadas: cada réplica se puede repetir igual.",
        cx,
    )
    .child(picker)
    .child(div().text_xs().text_color(colors.fg_muted).child(format!(
        "Corrida {} · versión {} · semillas {}",
        run.id,
        run.engine,
        run.experiment.seeds.label()
    )))
    .child(
        Button::new("exp-csv", "Exportar CSV")
            .variant(ButtonVariant::Ghost)
            .on_click(act(this, |w| w.export_experiment_csv())),
    );
    vec![
        head.into_any_element(),
        form::section("Resumen por variable", "", cx)
            .children(summary_rows(plant, run, cx))
            .into_any_element(),
        form::section("Por réplica", "", cx)
            .children(replica_rows(plant, run, cx))
            .into_any_element(),
    ]
}
