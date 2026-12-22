//! «envasado [estado | iniciar [L] | parar]» (ADR 0013).

use super::{ConsoleError, Request};
use crate::command::Command;
use crate::cost;
use crate::formula::{parse_number, plain};
use crate::packaging::PackagingCommand;
use crate::plant::Plant;

pub(super) fn parse(rest: &[&str]) -> Result<Request, ConsoleError> {
    let run = |c| Ok(Request::Run(Command::Packaging(c)));
    match rest {
        [] | ["estado"] => Ok(Request::Packaging),
        ["iniciar"] => run(PackagingCommand::Start { liters: None }),
        ["iniciar", l] => match parse_number(l) {
            Some(liters) => run(PackagingCommand::Start {
                liters: Some(liters),
            }),
            None => Err(ConsoleError::Invalid((*l).into())),
        },
        ["parar"] => run(PackagingCommand::Stop),
        [other, ..] => Err(ConsoleError::Invalid((*other).into())),
    }
}

/// Estado de la línea, máquina por máquina, y lo producido.
pub fn answer(plant: &Plant) -> Vec<String> {
    let k = &plant.project.packaging;
    if k.is_empty() {
        return vec!["El proyecto no tiene línea de envasado.".into()];
    }
    let r = plant.packaging();
    let mut out = vec![format!(
        "Línea: {} · {} de {} botellas entraron · {} buenas, {} cajas, {} tarimas, {} \
         rechazadas · merma {} L · OEE de la línea {}",
        r.state.label(),
        r.started,
        r.planned,
        r.bottles,
        r.cases,
        r.pallets,
        r.rejected,
        plain((r.scrap_l * 100.0).round() / 100.0),
        match r.oee(k.bottleneck_per_s(), plant.sim_time_s) {
            v if v.is_finite() => format!("{:.1} %", 100.0 * v),
            _ => "—".into(),
        }
    )];
    for (i, s) in k.stations.iter().enumerate() {
        let tag = plant
            .project
            .equipment(&s.equipment_id)
            .map_or(s.equipment_id.0.clone(), |e| e.tag.clone());
        let st = r.stations.get(i).cloned().unwrap_or_default();
        let state = plant
            .project
            .equipment(&s.equipment_id)
            .map_or("—", |e| e.state.label());
        let why = st
            .down
            .map_or(String::new(), |c| format!(" ({})", c.label()));
        let buffer = if i + 1 < k.stations.len() {
            format!(" · transportador {}/{}", st.buffer, s.buffer)
        } else {
            String::new()
        };
        out.push(format!(
            "  {tag} {}: {state}{why} · {} hechas, {} buenas{buffer}",
            s.role.label(),
            st.made,
            st.good
        ));
    }
    if let Some(lot) = &r.lot_id {
        out.push(format!("Producto terminado en el lote {lot}"));
    }
    let c = match plant.project.open_batch().or(plant.project.batches.last()) {
        Some(b) => cost::batch_cost(plant, &b.id),
        None => None,
    };
    if let Some(c) = c
        && let Some(per) = c.per_bottle()
    {
        let case = c.per_case().map_or(String::new(), |x| {
            format!(", {} por caja", c.currency.format(x))
        });
        out.push(format!(
            "Costo del lote {}: {} por botella{case}",
            c.scope,
            c.currency.format(per)
        ));
    }
    out
}
