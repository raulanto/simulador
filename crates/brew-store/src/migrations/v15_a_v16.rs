//! v15 → v16: giro y espejo de cada equipo (`Style::rotation`, `Style::mirrored`), tuberías
//! trazadas con quiebres, DN por boquilla (`Port::dn`), NPSH requerido de la bomba
//! (`Design::npsh_required_m`), áreas asignadas a mano (`Drawing::assigned`) y la falla
//! `PipeFault::StuckValve`. Todos los campos nuevos son opcionales o vacíos por defecto (0°, sin
//! espejo, sin DN, sin asignaciones), que es como se dibujaba y simulaba todo antes, así que el
//! documento no cambia.

use serde_json::Value;

use crate::error::StoreError;

pub fn migrate(doc: Value) -> Result<Value, StoreError> {
    Ok(doc)
}
