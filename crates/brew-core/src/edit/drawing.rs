//! Ediciones del dibujo del P&ID (áreas, anotaciones, líneas de señal, guías y hoja): cada una
//! se guarda como el dibujo antes y después, con su descripción para la bitácora. Renumerar un
//! área cambia los tags de sus equipos y de los instrumentos de su lazo en un solo paso.

use super::Edit;
use super::params::validated;
use crate::command::{CommandError, EditCommand};
use crate::drawing::{Drawing, drawing_problem, renumber};
use crate::id::ElementId;
use crate::project::Project;

fn bad(msg: impl Into<String>) -> CommandError {
    CommandError::InvalidParameter(msg.into())
}

fn put<T: Clone>(list: &mut Vec<T>, same: impl Fn(&T) -> bool, item: &T) -> bool {
    match list.iter().position(same) {
        Some(i) => {
            list[i] = item.clone();
            false
        }
        None => {
            list.push(item.clone());
            true
        }
    }
}

fn take<T>(list: &mut Vec<T>, same: impl Fn(&T) -> bool) -> Option<T> {
    list.iter().position(same).map(|i| list.remove(i))
}

/// Si el comando es del dibujo, su plan.
pub(super) fn plan_drawing(
    command: &EditCommand,
    p: &Project,
) -> Option<Result<Edit, CommandError>> {
    let mut d = p.drawing.clone();
    let label = match command {
        EditCommand::SetArea { area } => {
            let new = put(&mut d.areas, |a| a.id == area.id, area);
            format!(
                "Área {} {}",
                area.title(),
                if new { "creada" } else { "guardada" }
            )
        }
        EditCommand::RemoveArea { area_id } => {
            if d.areas.iter().any(|a| a.parent.as_ref() == Some(area_id)) {
                return Some(Err(bad(
                    "el área contiene otras: quítalas o muévelas antes",
                )));
            }
            d.assigned.retain(|(_, a)| a != area_id);
            match take(&mut d.areas, |a| &a.id == area_id) {
                Some(a) => format!("Área {} quitada", a.title()),
                None => return Some(Err(bad(format!("no hay área {area_id}")))),
            }
        }
        EditCommand::SetAnnotation { annotation } => {
            put(&mut d.annotations, |a| a.id == annotation.id, annotation);
            format!("{} «{}» guardada", annotation.kind.label(), annotation.text)
        }
        EditCommand::RemoveAnnotation { annotation_id } => {
            match take(&mut d.annotations, |a| &a.id == annotation_id) {
                Some(a) => format!("{} «{}» quitada", a.kind.label(), a.text),
                None => return Some(Err(bad(format!("no hay anotación {annotation_id}")))),
            }
        }
        EditCommand::SetSignal { signal } => {
            put(&mut d.signals, |s| s.id == signal.id, signal);
            format!(
                "Línea de señal {} {} → {}",
                signal.kind.label().to_lowercase(),
                tag(p, &signal.from),
                tag(p, &signal.to)
            )
        }
        EditCommand::RemoveSignal { signal_id } => {
            match take(&mut d.signals, |s| &s.id == signal_id) {
                Some(s) => format!(
                    "Línea de señal {} → {} quitada",
                    tag(p, &s.from),
                    tag(p, &s.to)
                ),
                None => return Some(Err(bad(format!("no hay línea de señal {signal_id}")))),
            }
        }
        EditCommand::SetSheet { sheet } => {
            d.sheet = (**sheet).clone();
            format!(
                "Hoja {} {} a {}",
                sheet.size.label(),
                sheet.orientation.label().to_lowercase(),
                sheet.scale_text()
            )
        }
        EditCommand::AssignArea {
            equipment_id,
            area_id,
        } => {
            let Some(e) = p.equipment(equipment_id) else {
                return Some(Err(CommandError::UnknownEquipment(equipment_id.clone())));
            };
            d.assigned.retain(|(id, _)| id != equipment_id);
            match area_id {
                Some(a) => {
                    let Some(area) = p.drawing.area(a) else {
                        return Some(Err(bad(format!("no hay área {a}"))));
                    };
                    d.assigned.push((equipment_id.clone(), a.clone()));
                    format!("{} puesto a mano en el área {}", e.tag, area.title())
                }
                None => format!("{} vuelve al área por su posición", e.tag),
            }
        }
        EditCommand::SetGuides { guides } => {
            d.guides = guides.clone();
            format!("Guías del plano: {}", guides.len())
        }
        EditCommand::RenumberArea { area_id } => return Some(renumber_area(p, area_id)),
        _ => return None,
    };
    Some(drawing_edit(p, label, d))
}

fn tag(p: &Project, id: &ElementId) -> String {
    p.sensor(id)
        .map(|s| s.tag.clone())
        .or_else(|| p.equipment(id).map(|e| e.tag.clone()))
        .unwrap_or_else(|| id.0.clone())
}

fn drawing_edit(p: &Project, label: String, to: Drawing) -> Result<Edit, CommandError> {
    if let Some(why) = drawing_problem(p, &to) {
        return Err(bad(why));
    }
    Ok(Edit::Drawing {
        label,
        from: Box::new(p.drawing.clone()),
        to: Box::new(to),
    })
}

fn renumber_area(p: &Project, area_id: &ElementId) -> Result<Edit, CommandError> {
    let area = p
        .drawing
        .area(area_id)
        .ok_or_else(|| bad(format!("no hay área {area_id}")))?;
    if area.series == 0 {
        return Err(bad(format!(
            "el área {} no tiene serie de numeración",
            area.title()
        )));
    }
    let changes = renumber(p, area_id);
    if changes.is_empty() {
        return Err(bad(format!(
            "los tags del área {} ya siguen su serie",
            area.title()
        )));
    }
    let edits = changes
        .iter()
        .filter_map(|c| {
            if c.sensor {
                let from = p.sensor(&c.id)?.clone();
                let mut to = from.clone();
                to.tag = c.to.clone();
                Some(Edit::Sensor {
                    from: Box::new(from),
                    to: Box::new(to),
                })
            } else {
                Some(Edit::Rename {
                    id: c.id.clone(),
                    from: c.from.clone(),
                    to: c.to.clone(),
                })
            }
        })
        .collect();
    validated(
        p,
        Edit::Batch {
            label: format!("Renumerar el área {}", area.title()),
            edits,
        },
    )
}
