//! Campos del inspector según la clase del nodo: material, proveedor y llegadas (Create),
//! recurso y tiempo con su distribución y vista previa (Process, Retardo), probabilidad
//! (Decide), atributos (Assign), receta (Batch), salida (Dispose), dictamen (Almacenamiento),
//! secuencia llamada (Proceso predefinido) y la tabla de captura o de lecturas.

use brew_core::materials::Inspection;
use brew_core::{Disposal, Distribution, Plant, Sequence, Step, StepKind, StepParams};
use ely_gpui_component::forms::Choice;
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, div};

use super::distribution::distribution;
use super::fields::{attributes, capture, choose, hint, none_or, number, opt, readings};
use super::node::section;
use crate::app::sequence_window::SequenceWindow;

/// Parámetros de un nodo recién agregado, para que funcione sin tocar nada.
pub fn defaults(kind: StepKind) -> StepParams {
    let mut p = StepParams::default();
    match kind {
        StepKind::Create => p.count = 1,
        StepKind::Module => {
            p.capacity = 1;
            p.duration = Some(Distribution::Fixed(60.0));
        }
        StepKind::Delay => p.duration = Some(Distribution::Fixed(60.0)),
        StepKind::Decide => p.chance = Some(0.5),
        StepKind::Batch => p.count = 1,
        StepKind::Separate => p.count = 2,
        StepKind::Transport => p.count = 1,
        _ => {}
    }
    p
}

pub fn fields(
    plant: &Plant,
    seq: &Sequence,
    step: &Step,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> AnyElement {
    let (p, id, inv) = (&step.params, &step.id, &plant.project.inventory);
    let none = || Choice::new("-", "— ninguno —");
    let materials: Vec<Choice> = std::iter::once(none())
        .chain(
            inv.materials
                .iter()
                .map(|m| Choice::new(m.id.0.clone(), format!("{} ({})", m.name, m.unit.symbol()))),
        )
        .collect();
    let unit = p
        .material_id
        .as_ref()
        .and_then(|m| inv.material(m))
        .map_or("", |m| m.unit.symbol());
    let title = |t| section(t, cx);
    let out = match step.kind {
        StepKind::Create => title("Llegadas (Create)")
            .child(choose(
                "mat",
                "Material",
                materials,
                opt(&p.material_id),
                (this, id),
                |s, v| s.params.material_id = none_or(v),
            ))
            .child(choose(
                "prov",
                "Proveedor",
                std::iter::once(none())
                    .chain(
                        inv.suppliers
                            .iter()
                            .map(|s| Choice::new(s.id.0.clone(), s.name.clone())),
                    )
                    .collect(),
                opt(&p.supplier_id),
                (this, id),
                |s, v| s.params.supplier_id = none_or(v),
            ))
            .child(number(
                "cant",
                "Cantidad por lote",
                p.quantity,
                (0.0, 100_000.0, 1.0),
                unit,
                (this, id),
                |s, v| s.params.quantity = v,
            ))
            .child(number(
                "n",
                "Lotes que llegan",
                f64::from(p.count),
                (1.0, 500.0, 1.0),
                "",
                (this, id),
                |s, v| s.params.count = v as u32,
            ))
            .child(number(
                "cada",
                "Cada",
                p.interval_s,
                (0.0, 864_000.0, 60.0),
                "s",
                (this, id),
                |s, v| s.params.interval_s = v,
            ))
            .child(super::value::arrivals(p, this, id))
            .child(hint(
                "Cada llegada es una recepción real: lote interno en cuarentena y su movimiento.",
                cx,
            )),
        StepKind::Module => title("Recurso y tiempo (Process)")
            .child(number(
                "cap",
                "Capacidad",
                f64::from(p.capacity.max(1)),
                (1.0, 50.0, 1.0),
                "a la vez",
                (this, id),
                |s, v| s.params.capacity = v as u32,
            ))
            .child(choose(
                "rec",
                "Equipo",
                std::iter::once(none())
                    .chain(plant.project.equipment.iter().map(|e| {
                        Choice::new(e.id.0.clone(), format!("{} · {}", e.tag, e.kind.label()))
                    }))
                    .collect(),
                opt(&p.resource),
                (this, id),
                |s, v| s.params.resource = none_or(v),
            ))
            .child(hint(
                "El equipo se enciende mientras atiende y se apaga cuando nadie lo usa.",
                cx,
            ))
            .child(distribution(p.duration, this, id, cx))
            .child(super::abandon::abandon(p, this, id, cx)),
        StepKind::Delay => title("Tiempo").child(distribution(p.duration, this, id, cx)),
        StepKind::Transport => super::trip::trip(plant, p, materials, unit, (this, id), cx),
        StepKind::Decide => {
            let chance = p.chance;
            title("Decide")
                .child(choose(
                    "modo",
                    "Decide por",
                    vec![
                        Choice::new("prob", "Probabilidad"),
                        Choice::new("cond", "Condición"),
                    ],
                    if chance.is_some() { "prob" } else { "cond" }.into(),
                    (this, id),
                    |s, v| {
                        s.params.chance = (v == "prob").then_some(s.params.chance.unwrap_or(0.5))
                    },
                ))
                .children(chance.map(|c| {
                    number(
                        "prob",
                        "Sale por «Sí»",
                        c * 100.0,
                        (0.0, 100.0, 1.0),
                        "%",
                        (this, id),
                        |s, v| s.params.chance = Some(v / 100.0),
                    )
                }))
                .child(hint("Con semilla fija: la misma corrida sale igual.", cx))
        }
        StepKind::Assign => attributes(step, this, cx),
        StepKind::Batch => title("Lote de producción (Batch)")
            .child(number(
                "n",
                "Junta",
                f64::from(p.count.max(1)),
                (1.0, 100.0, 1.0),
                "entidades",
                (this, id),
                |s, v| s.params.count = v as u32,
            ))
            .child(choose(
                "receta",
                "Receta",
                std::iter::once(none())
                    .chain(
                        plant
                            .project
                            .recipes
                            .iter()
                            .map(|r| Choice::new(r.id.0.clone(), r.name.clone())),
                    )
                    .collect(),
                opt(&p.recipe_id),
                (this, id),
                |s, v| s.params.recipe_id = none_or(v),
            ))
            .child(hint(
                "Crea el lote de producción y reserva toda la receta por FEFO (en E0).",
                cx,
            )),
        StepKind::Separate => title("Separar").child(number(
            "n",
            "En",
            f64::from(p.count.max(1)),
            (1.0, 100.0, 1.0),
            "entidades",
            (this, id),
            |s, v| s.params.count = v as u32,
        )),
        StepKind::Dispose => title("Salida (Dispose)").child(choose(
            "salida",
            "La entidad sale",
            Disposal::ALL
                .map(|d| Choice::new(format!("{d:?}"), d.label()))
                .to_vec(),
            format!("{:?}", p.disposal),
            (this, id),
            |s, v| {
                if let Some(d) = Disposal::ALL.into_iter().find(|d| format!("{d:?}") == v) {
                    s.params.disposal = d;
                }
            },
        )),
        StepKind::Storage => title("Almacén")
            .child(choose(
                "dict",
                "Dictamen del lote",
                vec![
                    Choice::new("-", "— ninguno —"),
                    Choice::new("Approved", "Aprobar"),
                    Choice::new("Quarantine", "Dejar en cuarentena"),
                    Choice::new("Rejected", "Rechazar"),
                ],
                p.inspection.map_or("-".into(), |i| format!("{i:?}")),
                (this, id),
                |s, v| {
                    s.params.inspection = [
                        Inspection::Approved,
                        Inspection::Quarantine,
                        Inspection::Rejected,
                    ]
                    .into_iter()
                    .find(|i| format!("{i:?}") == v)
                },
            ))
            .child(choose(
                "mat",
                "Comprobar material",
                materials,
                opt(&p.material_id),
                (this, id),
                |s, v| s.params.material_id = none_or(v),
            ))
            .child(number(
                "cant",
                "Al menos",
                p.quantity,
                (0.0, 100_000.0, 1.0),
                unit,
                (this, id),
                |s, v| s.params.quantity = v,
            )),
        StepKind::Predefined => title("Proceso predefinido").child(choose(
            "llama",
            "Ejecuta",
            std::iter::once(none())
                .chain(
                    plant
                        .project
                        .sequences
                        .iter()
                        .filter(|s| s.id != seq.id)
                        .map(|s| Choice::new(s.id.0.clone(), s.name.clone())),
                )
                .collect(),
            opt(&p.call),
            (this, id),
            |s, v| s.params.call = none_or(v),
        )),
        StepKind::ManualInput => capture(step, this, cx),
        StepKind::Data => readings(plant, step, cx),
        StepKind::Document => title("Documento").child(hint(
            "Deja en la bitácora un registro con el texto del nodo y su nota.",
            cx,
        )),
        _ => return div().into_any_element(),
    };
    out.into_any_element()
}
