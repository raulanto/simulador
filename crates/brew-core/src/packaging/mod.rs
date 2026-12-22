//! Línea de envasado (ADR 0013): máquinas en serie con transportadores que acumulan, insumos
//! por botella y producto terminado trazable. La marcha está en `plant/packaging.rs`.

mod check;
mod line;
mod run;

pub use check::problems;
pub use line::{Packaging, Role, Station};
pub use run::{LineRun, LineState, MICRO_STOP_S, StationRun};

use crate::equipment::EquipmentKind;
use crate::module::ProcessModule;
use crate::stage::Stage;

/// El envasado como módulo de proceso: la etapa E8 y equipos sin física (`Generic`).
pub struct Bottling;

impl ProcessModule for Bottling {
    fn name(&self) -> &'static str {
        "Envasado"
    }

    fn stages(&self) -> &'static [Stage] {
        &[Stage::E8ReadyForPackaging]
    }

    fn equipment(&self) -> &'static [EquipmentKind] {
        &[EquipmentKind::Generic]
    }
}

use serde::{Deserialize, Serialize};

/// Órdenes de la línea; piden «Gestionar lotes».
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PackagingCommand {
    /// Envasa el lote abierto: `liters` o, sin ellos, el volumen de su receta. Aparta los
    /// insumos de todas las botellas (todo o nada).
    Start { liters: Option<f64> },
    /// Termina antes: consume lo usado, libera lo demás y registra lo envasado.
    Stop,
}

impl crate::project::Project {
    /// Ciclo ideal de un equipo: el de manufactura o, en la línea de envasado, el que da su
    /// velocidad.
    pub fn ideal_cycle_s(&self, id: &crate::id::ElementId) -> Option<f64> {
        self.manufacturing.ideal_cycle_s(id).or_else(|| {
            self.packaging
                .station(id)
                .filter(|s| s.rate_per_min > 0.0)
                .map(|s| 60.0 / s.rate_per_min)
        })
    }
}
