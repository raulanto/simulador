//! Ediciones de la capa eléctrica (acometidas, tableros y circuitos): cada una guarda la capa
//! antes y después, con deshacer, y se valida contra lo que la usa.

use super::Edit;
use crate::command::{CommandError, EditCommand};
use crate::electrical::Electrical;
use crate::project::Project;

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::InvalidParameter(msg.into())
}

fn put<T: Clone>(list: &mut Vec<T>, same: impl Fn(&T) -> bool, item: &T) {
    match list.iter().position(same) {
        Some(i) => list[i] = item.clone(),
        None => list.push(item.clone()),
    }
}

/// Si el comando es de la capa eléctrica, su plan.
pub(super) fn plan_electrical(
    command: &EditCommand,
    p: &Project,
) -> Option<Result<Edit, CommandError>> {
    let mut el = p.electrical.clone();
    let label = match command {
        EditCommand::SetSupply { supply } => {
            if !(supply.voltage_v > 0.0 && matches!(supply.phases, 1 | 3) && supply.max_a > 0.0) {
                return Some(Err(bad(
                    "la acometida necesita tensión, 1 o 3 fases y corriente máxima",
                )));
            }
            put(&mut el.supplies, |s| s.id == supply.id, supply);
            format!("Acometida {} · {:.0} V", supply.tag, supply.voltage_v)
        }
        EditCommand::SetBoard { board } => {
            if el.supply(&board.supply_id).is_none() {
                return Some(Err(bad(format!("no hay acometida {}", board.supply_id))));
            }
            put(&mut el.boards, |b| b.id == board.id, board);
            format!("Tablero {} {}", board.tag, board.name)
        }
        EditCommand::SetCircuit { circuit } => {
            if let Some(why) = Electrical::circuit_problem(circuit) {
                return Some(Err(bad(why)));
            }
            if el.board(&circuit.board_id).is_none() {
                return Some(Err(bad(format!("no hay tablero {}", circuit.board_id))));
            }
            if let Some(id) = circuit.loads.iter().find(|id| p.equipment(id).is_none()) {
                return Some(Err(CommandError::UnknownEquipment(id.clone())));
            }
            // Una carga va en un solo circuito: se saca de cualquier otro.
            for other in el.circuits.iter_mut().filter(|c| c.id != circuit.id) {
                other.loads.retain(|l| !circuit.loads.contains(l));
            }
            put(&mut el.circuits, |c| c.id == circuit.id, circuit);
            format!("Circuito {} · {} cargas", circuit.tag, circuit.loads.len())
        }
        EditCommand::RemoveElectrical { id } => {
            if el.boards.iter().any(|b| &b.supply_id == id) {
                return Some(Err(bad(
                    "esa acometida alimenta tableros: quítalos primero",
                )));
            }
            if el.circuits.iter().any(|c| &c.board_id == id) {
                return Some(Err(bad("ese tablero tiene circuitos: quítalos primero")));
            }
            let before = el.supplies.len() + el.boards.len() + el.circuits.len();
            el.supplies.retain(|s| &s.id != id);
            el.boards.retain(|b| &b.id != id);
            el.circuits.retain(|c| &c.id != id);
            if before == el.supplies.len() + el.boards.len() + el.circuits.len() {
                return Some(Err(bad(format!("no hay {id} en la capa eléctrica"))));
            }
            format!("{id} quitado de la capa eléctrica")
        }
        _ => return None,
    };
    Some(Ok(Edit::Electrical {
        label,
        from: Box::new(p.electrical.clone()),
        to: Box::new(el),
    }))
}
