//! Variables y hojas (ADR 0010): cada cambio guarda el bloque entero antes y después, con
//! deshacer. No tocan el plano, así que se permiten con una secuencia en marcha.

use super::Edit;
use crate::command::{CommandError, EditCommand};
use crate::formula::{Axis, Formulas, parse_cell, problems, usage};
use crate::project::Project;

fn invalid(why: impl Into<String>) -> CommandError {
    CommandError::InvalidParameter(why.into())
}

pub(super) fn plan_formulas(
    command: &EditCommand,
    p: &Project,
) -> Option<Result<Edit, CommandError>> {
    if !matches!(
        command,
        EditCommand::SetFormula { .. }
            | EditCommand::RemoveFormula { .. }
            | EditCommand::SetSpreadsheet { .. }
            | EditCommand::RemoveSpreadsheet { .. }
            | EditCommand::SetCells { .. }
            | EditCommand::ShiftSheet { .. }
    ) {
        return None;
    }
    let mut f = p.formulas.clone();
    let label = match change(command, p, &mut f) {
        Ok(label) => label,
        Err(e) => return Some(Err(e)),
    };
    Some(Ok(Edit::Formulas {
        label,
        from: Box::new(p.formulas.clone()),
        to: Box::new(f),
    }))
}

fn sheet_index(f: &Formulas, id: &crate::ElementId) -> Result<usize, CommandError> {
    f.sheets
        .iter()
        .position(|s| &s.id == id)
        .ok_or_else(|| invalid(format!("no hay hoja {id}")))
}

fn change(command: &EditCommand, p: &Project, f: &mut Formulas) -> Result<String, CommandError> {
    match command {
        EditCommand::SetFormula { formula } => {
            let why: Vec<String> = problems(f, formula).into_iter().map(|(_, m)| m).collect();
            if !why.is_empty() {
                return Err(invalid(why.join("; ")));
            }
            match f.variables.iter().position(|v| v.id == formula.id) {
                Some(i) => {
                    let old = f.variables[i].name.clone();
                    if old.to_lowercase() != formula.name.to_lowercase() {
                        let users = usage(p, &old);
                        if !users.is_empty() {
                            return Err(invalid(format!(
                                "«{old}» se usa en {}: cambia esas fórmulas antes de renombrarla",
                                users.join(", ")
                            )));
                        }
                    }
                    f.variables[i] = (**formula).clone();
                }
                None => f.variables.push((**formula).clone()),
            }
            Ok(format!("Variable «{}» guardada", formula.name))
        }
        EditCommand::RemoveFormula { formula_id } => {
            let i = f
                .variables
                .iter()
                .position(|v| &v.id == formula_id)
                .ok_or_else(|| invalid(format!("no hay variable {formula_id}")))?;
            let name = f.variables[i].name.clone();
            let users = usage(p, &name);
            if !users.is_empty() {
                return Err(invalid(format!("«{name}» se usa en {}", users.join(", "))));
            }
            f.variables.remove(i);
            Ok(format!("Variable «{name}» quitada"))
        }
        EditCommand::SetSpreadsheet { sheet } => {
            match f.sheets.iter().position(|s| s.id == sheet.id) {
                Some(i) => {
                    if f.sheets[i].name != sheet.name {
                        f.rename_sheet(&sheet.id, &sheet.name).map_err(invalid)?;
                    }
                    let s = &mut f.sheets[i];
                    (s.rows, s.cols, s.frozen) =
                        (sheet.rows.max(1), sheet.cols.max(1), sheet.frozen);
                }
                None => {
                    let mut s = (**sheet).clone();
                    let name = std::mem::take(&mut s.name);
                    f.sheets.push(s);
                    f.rename_sheet(&sheet.id, &name).map_err(invalid)?;
                }
            }
            Ok(format!("Hoja «{}» guardada", sheet.name.trim()))
        }
        EditCommand::RemoveSpreadsheet { sheet_id } => {
            let i = sheet_index(f, sheet_id)?;
            let gone = f.sheets.remove(i);
            Ok(format!("Hoja «{}» quitada", gone.name))
        }
        EditCommand::SetCells { sheet_id, cells } => {
            let i = sheet_index(f, sheet_id)?;
            for (key, raw) in cells {
                let c =
                    parse_cell(key).ok_or_else(|| invalid(format!("«{key}» no es una celda")))?;
                f.sheets[i].set(c.col, c.row, raw);
            }
            let s = &f.sheets[i];
            Ok(match cells.as_slice() {
                [(key, raw)] if raw.is_empty() => format!("{}!{key} borrada", s.name),
                [(key, raw)] => format!("{}!{key} = {raw}", s.name),
                many => format!("{} celdas de «{}»", many.len(), s.name),
            })
        }
        EditCommand::ShiftSheet {
            sheet_id,
            axis,
            at,
            count,
        } => {
            let i = sheet_index(f, sheet_id)?;
            let name = f.sheets[i].name.clone();
            f.shift(sheet_id, *axis, *at, *count).map_err(invalid)?;
            let what = match axis {
                Axis::Rows => "filas",
                Axis::Cols => "columnas",
            };
            Ok(if *count > 0 {
                format!("{count} {what} insertadas en «{name}»")
            } else {
                format!("{} {what} quitadas de «{name}»", -count)
            })
        }
        _ => Err(invalid("la orden no es de fórmulas")),
    }
}
