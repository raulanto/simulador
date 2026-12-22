//! Tablas de la corrida, plegadas para no estorbar: resumen por variable (n, media, desviación,
//! IC 95 %, mínimo y máximo) y una fila por réplica con su semilla, ordenable por cualquier
//! variable.

use brew_core::Project;
use brew_core::experiment::ExperimentRun;
use ely_gpui_component::{
    data_display::{Badge, Tone},
    layout::{Accordion, AccordionItem},
    tables::Table,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::num;
use crate::app::PlantWindow;
use crate::views::rules::menu;

fn summary(p: &Project, run: &ExperimentRun) -> Table {
    let head = [
        "Variable",
        "n",
        "Media",
        "Desviación",
        "IC 95 % ±",
        "Mínimo",
        "Máximo",
        "Precisión",
    ];
    run.experiment
        .responses
        .iter()
        .zip(&run.summary)
        .fold(Table::new(head), |t, (k, s)| {
            let precision = if s.wide() {
                let more = s
                    .replicas_for(0.1 * s.mean.abs())
                    .map_or(String::new(), |n| format!(": unas {n} réplicas"));
                Badge::new(format!("IC ancho{more}")).tone(Tone::Warning)
            } else {
                Badge::new("Buena").tone(Tone::Success)
            };
            t.row([
                div().child(k.label(p)).into_any_element(),
                div().child(s.n.to_string()).into_any_element(),
                div().child(num(s.mean)).into_any_element(),
                div().child(num(s.sd)).into_any_element(),
                div().child(num(s.half_width)).into_any_element(),
                div().child(num(s.min)).into_any_element(),
                div().child(num(s.max)).into_any_element(),
                precision.into_any_element(),
            ])
        })
}

fn replicas(p: &Project, run: &ExperimentRun, sort: Option<usize>) -> Table {
    let mut head = vec!["Réplica".to_string(), "Semilla".to_string()];
    head.extend(run.experiment.responses.iter().map(|r| r.label(p)));
    let mut order: Vec<usize> = (0..run.values.len()).collect();
    if let Some(v) = sort {
        let key = |k: &usize| run.values[*k].get(v).copied().flatten();
        // Sin valor al final; los demás de menor a mayor.
        order.sort_by(|a, b| match (key(a), key(b)) {
            (Some(x), Some(y)) => x.total_cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a.cmp(b),
        });
    }
    order.into_iter().fold(Table::new(head), |t, k| {
        let mut cells = vec![
            (k + 1).to_string(),
            run.seeds.get(k).copied().unwrap_or_default().to_string(),
        ];
        cells.extend(run.values[k].iter().map(|v| v.map_or("—".into(), num)));
        t.row(cells.into_iter().map(|c| div().child(c)))
    })
}

pub fn tables(
    w: &PlantWindow,
    p: &Project,
    run: &ExperimentRun,
    this: &Entity<PlantWindow>,
    _cx: &App,
) -> AnyElement {
    let sort = w
        .experiments
        .sort
        .filter(|v| *v < run.experiment.responses.len());
    let by = sort.map_or("réplica".to_string(), |v| {
        run.experiment.responses[v].label(p)
    });
    let order = menu(
        "exp-orden",
        format!("Ordenar por: {by}"),
        std::iter::once((None, "Réplica".to_string())).chain(
            run.experiment
                .responses
                .iter()
                .enumerate()
                .map(|(i, r)| (Some(i), format!("{} (menor a mayor)", r.label(p)))),
        ),
        true,
        this,
        |w, s, _| w.experiments.sort = s,
    );
    Accordion::new(format!("exp-tablas-{}", run.id))
        .multiple()
        .item(AccordionItem::new("Resumen por variable").child(summary(p, run)))
        .item(
            AccordionItem::new(format!("Por réplica · {}", run.values.len())).child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(order)
                    .child(replicas(p, run, sort)),
            ),
        )
        .into_any_element()
}
