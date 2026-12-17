//! Lecturas en texto: valor con las cifras que da la resolución del sensor y su unidad.

use brew_core::{Plant, Sensor};

pub fn reading(plant: &Plant, s: &Sensor) -> String {
    let unit = s.unit.symbol();
    match plant.readings().get(&s.id) {
        Some(v) => {
            let decimals = (-s.resolution.max(1e-3).log10()).ceil().max(0.0) as usize;
            // + 0.0 convierte el -0.0 del redondeo en 0.0.
            format!("{:.decimals$} {unit}", v + 0.0)
        }
        None => format!("— {unit}"),
    }
}

/// Las lecturas de los sensores de un equipo, en una línea.
pub fn equipment_readings(plant: &Plant, equipment: &brew_core::ElementId) -> Option<String> {
    let values: Vec<String> = plant
        .project
        .sensors
        .iter()
        .filter(|s| &s.equipment_id == equipment)
        .map(|s| reading(plant, s))
        .collect();
    (!values.is_empty() && !plant.readings().is_empty()).then(|| values.join(" · "))
}
