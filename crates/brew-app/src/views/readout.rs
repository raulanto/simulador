//! Lecturas en texto, en la unidad de visualización del sensor o del proyecto, con las cifras
//! que da la resolución del sensor y su diagnóstico NAMUR NE 107 cuando no es OK.

use brew_core::{Ne107, Plant, Sensor};

/// Decimales que da la resolución del sensor en la unidad en que se muestra.
pub fn decimals(plant: &Plant, s: &Sensor, si: f64) -> usize {
    let step = (plant.shown(s, si + s.resolution) - plant.shown(s, si)).abs();
    (-step.max(1e-4).log10()).ceil().max(0.0) as usize
}

/// Valor en la unidad de visualización, sin símbolo.
pub fn number(plant: &Plant, s: &Sensor, si: f64) -> String {
    let d = decimals(plant, s, si);
    // + 0.0 convierte el -0.0 del redondeo en 0.0.
    format!("{:.d$}", plant.shown(s, si) + 0.0)
}

pub fn reading(plant: &Plant, s: &Sensor) -> String {
    let unit = plant.unit_of(s).symbol();
    let status = plant.diagnosis(&s.id).status;
    match plant.reading_or_raw(&s.id) {
        Some(_) if !status.reliable() => format!("— {unit} (NE 107 {})", status.code()),
        Some(v) if status != Ne107::Ok => {
            format!("{} {unit} ({})", number(plant, s, v), status.code())
        }
        Some(v) => format!("{} {unit}", number(plant, s, v)),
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
