//! Campos de un nodo Transport (ADR 0015): origen y destino en la red de transporte, tipo de
//! vehículo, material, cargas (líneas del pedido) y lo que lleva cada una.

use brew_core::transport::VehicleKind;
use brew_core::{ElementId, Plant, StepParams};
use ely_gpui_component::forms::Choice;
use gpui::{App, Entity, ParentElement};

use super::fields::{choose, hint, none_or, number, opt};
use super::node::section;
use crate::app::sequence_window::SequenceWindow;

pub(super) fn trip(
    plant: &Plant,
    p: &StepParams,
    materials: Vec<Choice>,
    unit: &'static str,
    (this, id): (&Entity<SequenceWindow>, &ElementId),
    cx: &App,
) -> gpui::Div {
    let t = &plant.project.transport;
    let none = || Choice::new("-", "— ninguno —");
    let nodes: Vec<Choice> = std::iter::once(none())
        .chain(
            t.nodes
                .iter()
                .map(|n| Choice::new(n.id.0.clone(), n.name.clone())),
        )
        .collect();
    let kinds = std::iter::once(Choice::new("-", "El libre más cercano"))
        .chain(
            VehicleKind::ALL
                .iter()
                .map(|k| Choice::new(format!("{k:?}"), k.label())),
        )
        .collect();
    let kind = p.vehicle_kind.map_or("-".into(), |k| format!("{k:?}"));
    section("Viaje (Transport)", cx)
        .child(choose(
            "desde",
            "Desde",
            nodes.clone(),
            opt(&p.from_node),
            (this, id),
            |s, v| s.params.from_node = none_or(v),
        ))
        .child(choose(
            "hasta",
            "Hasta",
            nodes,
            opt(&p.to_node),
            (this, id),
            |s, v| s.params.to_node = none_or(v),
        ))
        .child(choose(
            "vehiculo",
            "Vehículo",
            kinds,
            kind,
            (this, id),
            |s, v| {
                s.params.vehicle_kind = VehicleKind::ALL
                    .into_iter()
                    .find(|k| format!("{k:?}") == v)
            },
        ))
        .child(choose(
            "carga",
            "Material",
            materials,
            opt(&p.material_id),
            (this, id),
            |s, v| s.params.material_id = none_or(v),
        ))
        .child(number(
            "lineas",
            "Cargas (líneas)",
            f64::from(p.count.max(1)),
            (1.0, 100.0, 1.0),
            "",
            (this, id),
            |s, v| s.params.count = v.max(1.0) as u32,
        ))
        .child(number(
            "por-carga",
            "Cada carga",
            p.quantity,
            (0.0, 100_000.0, 1.0),
            unit,
            (this, id),
            |s, v| s.params.quantity = v.max(0.0),
        ))
        .child(hint(
            "Espera vehículo (cola del nodo) y luego el viaje (tiempo en el paso). Las cargas del mismo origen y destino que caben juntas van en un viaje. Sin ruta o sin vehículo sale por «No».",
            cx,
        ))
        .children(t.nodes.is_empty().then(|| {
            hint(
                "Este proyecto no tiene red de transporte: configúrala en «Logística y transporte».",
                cx,
            )
        }))
}
