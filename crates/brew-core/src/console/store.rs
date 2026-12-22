//! Órdenes de la fase 1d: almacén, lotes de producción, trazabilidad, usuarios y autorizaciones.

use super::{ConsoleError, Request};
use crate::auth::AuthCommand;
use crate::materials::{Inspection, InventoryCommand};
use crate::production::BatchCommand;
use crate::{Command, ElementId, Project};

fn material(project: &Project, word: Option<&&str>) -> Result<ElementId, ConsoleError> {
    let w = word.ok_or(ConsoleError::Missing("el material"))?;
    project
        .inventory
        .materials
        .iter()
        .find(|m| m.code.eq_ignore_ascii_case(w) || m.id.0.eq_ignore_ascii_case(w))
        .map(|m| m.id.clone())
        .ok_or_else(|| ConsoleError::UnknownTag((*w).into()))
}

fn lot(project: &Project, word: Option<&&str>) -> Result<ElementId, ConsoleError> {
    let w = word.ok_or(ConsoleError::Missing("el lote"))?;
    project
        .inventory
        .lots
        .iter()
        .find(|l| l.id.0.eq_ignore_ascii_case(w))
        .map(|l| l.id.clone())
        .ok_or_else(|| ConsoleError::UnknownTag((*w).into()))
}

fn number(word: Option<&&str>, what: &'static str) -> Result<f64, ConsoleError> {
    let w = word.ok_or(ConsoleError::Missing(what))?;
    w.replace(',', ".")
        .parse()
        .map_err(|_| ConsoleError::Invalid((*w).into()))
}

fn run(c: Command) -> Result<Request, ConsoleError> {
    Ok(Request::Run(c))
}

/// `verb` ya en minúsculas; `None` si no es una orden de este módulo.
pub(super) fn parse(
    verb: &str,
    rest: &[&str],
    project: &Project,
) -> Option<Result<Request, ConsoleError>> {
    Some(match verb {
        "stock" => match rest.first() {
            None => Ok(Request::Stock(None)),
            w => material(project, w).map(|m| Request::Stock(Some(m))),
        },
        "recibir" => receive(rest, project),
        "inspeccionar" => (|| {
            let lot_id = lot(project, rest.first())?;
            let result = match rest.get(1).map(|w| w.to_lowercase()).as_deref() {
                Some("aprobar") => Inspection::Approved,
                Some("cuarentena") => Inspection::Quarantine,
                Some("rechazar") => Inspection::Rejected,
                Some(other) => return Err(ConsoleError::Invalid(other.into())),
                None => return Err(ConsoleError::Missing("aprobar, cuarentena o rechazar")),
            };
            let notes = rest.get(2..).unwrap_or_default().join(" ");
            run(Command::Inventory(InventoryCommand::Inspect {
                lot_id,
                result,
                notes,
            }))
        })(),
        "ajustar" => (|| {
            let lot_id = lot(project, rest.first())?;
            let delta = number(rest.get(1), "la cantidad con signo")?;
            let reason = rest.get(2..).unwrap_or_default().join(" ");
            run(Command::Inventory(InventoryCommand::Adjust {
                lot_id,
                delta,
                reason,
            }))
        })(),
        "devolver" => (|| {
            let lot_id = lot(project, rest.first())?;
            let quantity = number(rest.get(1), "la cantidad")?;
            let reason = rest.get(2..).unwrap_or_default().join(" ");
            run(Command::Inventory(InventoryCommand::Return {
                lot_id,
                quantity,
                reason,
            }))
        })(),
        "transferir" => (|| {
            let lot_id = lot(project, rest.first())?;
            let words = rest.get(1..).unwrap_or_default();
            let words = match words.first() {
                Some(w) if w.eq_ignore_ascii_case("a") => &words[1..],
                _ => words,
            };
            // La ubicación es lo más largo del principio que exista; lo demás, el motivo.
            let inv = &project.inventory;
            let n = (1..=words.len())
                .rev()
                .find(|n| inv.find_location(&words[..*n].join(" ")).is_some())
                .ok_or(ConsoleError::Missing("una ubicación que exista"))?;
            run(Command::Inventory(InventoryCommand::Transfer {
                lot_id,
                to: words[..n].join(" "),
                reason: words[n..].join(" "),
            }))
        })(),
        "lote" => batch(rest, project),
        "traza" => match rest.first() {
            Some(w) => Ok(Request::Trace((*w).into())),
            None => Err(ConsoleError::Missing(
                "un lote interno, del proveedor o de producción",
            )),
        },
        "usuario" => match rest.first() {
            None => Ok(Request::User(None)),
            Some(w) => project
                .users
                .iter()
                .find(|u| u.id.0.eq_ignore_ascii_case(w) || u.name.eq_ignore_ascii_case(w))
                .map(|u| Request::User(Some(u.id.clone())))
                .ok_or_else(|| ConsoleError::UnknownTag((*w).into())),
        },
        "autorizar" => match rest {
            [] => Ok(Request::Requests),
            [id, tail @ ..] => {
                let approve = match tail {
                    [] => true,
                    ["rechazar"] => false,
                    [other, ..] => return Some(Err(ConsoleError::Invalid((*other).into()))),
                };
                let request_id = ElementId::new(id.to_uppercase());
                run(Command::Auth(AuthCommand::Resolve {
                    request_id,
                    approve,
                }))
            }
        },
        _ => return None,
    })
}

/// `recibir MATERIAL CANTIDAD LOTE_PROVEEDOR DOCUMENTO [caduca AAAA-MM-DD] [en UBICACIÓN…]`
fn receive(rest: &[&str], project: &Project) -> Result<Request, ConsoleError> {
    let material_id = material(project, rest.first())?;
    let quantity = number(rest.get(1), "la cantidad")?;
    let supplier_lot = rest
        .get(2)
        .ok_or(ConsoleError::Missing("el lote del proveedor"))?;
    let document = rest
        .get(3)
        .ok_or(ConsoleError::Missing("la factura o remisión"))?;
    let mut expires = None;
    let mut location = String::new();
    let mut i = 4;
    while let Some(w) = rest.get(i) {
        match w.to_lowercase().as_str() {
            "caduca" => {
                let d = rest
                    .get(i + 1)
                    .ok_or(ConsoleError::Missing("la fecha AAAA-MM-DD"))?;
                expires = Some(d.parse().map_err(|_| ConsoleError::Invalid((*d).into()))?);
                i += 2;
            }
            "en" => {
                location = rest.get(i + 1..).unwrap_or_default().join(" ");
                break;
            }
            other => return Err(ConsoleError::Invalid(other.into())),
        }
    }
    let supplier_id = project
        .inventory
        .material(&material_id)
        .and_then(|m| m.supplier_id.clone())
        .or_else(|| project.inventory.suppliers.first().map(|s| s.id.clone()))
        .ok_or(ConsoleError::Missing("un proveedor en el catálogo"))?;
    run(Command::Inventory(InventoryCommand::Receive {
        material_id,
        supplier_id,
        document: (*document).into(),
        supplier_lot: (*supplier_lot).into(),
        quantity,
        expires,
        location,
        order: None,
        unit_cost: None,
    }))
}

/// `lote`, `lote crear [RECETA…]`, `lote cerrar`, `lote cancelar`.
fn batch(rest: &[&str], project: &Project) -> Result<Request, ConsoleError> {
    let open = || {
        project
            .open_batch()
            .map(|b| b.id.clone())
            .ok_or(ConsoleError::Missing("un lote abierto"))
    };
    match rest {
        [] => Ok(Request::Batch),
        ["crear", name @ ..] => {
            let name = name.join(" ").to_lowercase();
            let recipe = project
                .recipes
                .iter()
                .find(|r| name.is_empty() || r.name.to_lowercase() == name || r.id.0 == name)
                .ok_or(ConsoleError::UnknownRecipe(name))?;
            run(Command::Batch(BatchCommand::Create {
                recipe_id: recipe.id.clone(),
            }))
        }
        ["cerrar"] => run(Command::Batch(BatchCommand::Close { batch_id: open()? })),
        ["cancelar"] => run(Command::Batch(BatchCommand::Cancel { batch_id: open()? })),
        [other, ..] => Err(ConsoleError::Invalid((*other).into())),
    }
}
