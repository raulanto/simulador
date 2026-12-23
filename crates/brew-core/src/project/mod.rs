//! El proyecto de proceso: equipos, sensores, tuberías, interbloqueos, etapas y secuencias.

mod references;
mod stages;
mod store;
mod usage;
mod validate;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use crate::auth::{Role, User};
use crate::catalog::ComponentType;
use crate::connection::Connection;
use crate::equipment::Equipment;
use crate::id::ElementId;
use crate::interlock::Interlock;
use crate::materials::Inventory;
use crate::production::{Batch, Recipe};
use crate::sensor::Sensor;
use crate::sequence::Sequence;
use crate::stage::StageRule;

/// Versión del esquema que entiende este código.
pub const SCHEMA_VERSION: u32 = 29;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Mode {
    /// Los valores salen del motor de simulación.
    #[default]
    Test,
    /// Los valores saldrían de un driver de hardware (fase 1: no hay).
    Real,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Test => "prueba",
            Self::Real => "real",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub schema: u32,
    pub name: String,
    pub mode: Mode,
    pub equipment: Vec<Equipment>,
    pub sensors: Vec<Sensor>,
    pub connections: Vec<Connection>,
    pub interlocks: Vec<Interlock>,
    /// Condiciones de cada etapa, por id.
    pub stages: Vec<StageRule>,
    /// Las etapas del proceso en orden (esquema 14); sin la lista, las de la cervecería.
    #[serde(default = "crate::stage::brewing_stages")]
    pub stage_defs: Vec<crate::stage::StageDef>,
    pub sequences: Vec<Sequence>,
    // Fase 1d. Vacíos en archivos anteriores; la migración v3_a_v4 pone los roles base.
    #[serde(default)]
    pub roles: Vec<Role>,
    #[serde(default)]
    pub users: Vec<User>,
    #[serde(default)]
    pub inventory: Inventory,
    #[serde(default)]
    pub recipes: Vec<Recipe>,
    #[serde(default)]
    pub batches: Vec<Batch>,
    /// Tipos de componente del proyecto (esquema 7). Vacío en archivos viejos hasta migrar.
    #[serde(default)]
    pub catalog: Vec<ComponentType>,
    /// Configuración del proyecto (esquema 8): general, simulación, plano, almacén y alertas.
    #[serde(default)]
    pub settings: crate::settings::Settings,
    /// Tipos de instrumento del proyecto (esquema 9), aparte de los de equipo.
    #[serde(default)]
    pub instruments: Vec<crate::catalog::InstrumentType>,
    /// Clases de tubería del proyecto (esquema 12).
    #[serde(default)]
    pub pipe_classes: Vec<crate::piping::PipeClass>,
    /// Dibujo del P&ID (esquema 15): áreas, hoja, líneas de señal, anotaciones y guías.
    #[serde(default)]
    pub drawing: crate::drawing::Drawing,
    /// Capa eléctrica (esquema 17): acometidas, tableros y circuitos con sus cargas.
    #[serde(
        default,
        skip_serializing_if = "crate::electrical::Electrical::is_empty"
    )]
    pub electrical: crate::electrical::Electrical,
    /// Experimentos y sus corridas (esquema 18, ADR 0007).
    #[serde(
        default,
        skip_serializing_if = "crate::experiment::Experiments::is_empty"
    )]
    pub experiments: crate::experiment::Experiments,
    /// Variables con nombre y hojas de cálculo (esquema 21, ADR 0010).
    #[serde(default, skip_serializing_if = "crate::formula::Formulas::is_empty")]
    pub formulas: crate::formula::Formulas,
    /// Moneda y tarifas para costear corridas y lotes (esquema 22, ADR 0011).
    #[serde(default, skip_serializing_if = "crate::cost::CostSettings::is_empty")]
    pub costs: crate::cost::CostSettings,
    /// Fallas, mantenimiento, turnos y ciclos ideales (esquema 23, ADR 0012).
    #[serde(
        default,
        skip_serializing_if = "crate::manufacturing::Manufacturing::is_empty"
    )]
    pub manufacturing: crate::manufacturing::Manufacturing,
    /// Línea de envasado (esquema 24, ADR 0013).
    #[serde(default, skip_serializing_if = "crate::packaging::Packaging::is_empty")]
    pub packaging: crate::packaging::Packaging,
    /// Inventario y compras: políticas, proveedores y demanda (ADR 0014).
    #[serde(default, skip_serializing_if = "crate::supply::Supply::is_empty")]
    pub supply: crate::supply::Supply,
    /// Logística y transporte: red, flota, bandas y movimientos (ADR 0015).
    #[serde(default, skip_serializing_if = "crate::transport::Transport::is_empty")]
    pub transport: crate::transport::Transport,
    /// Módulos encendidos (esquema 29, ADR 0016). `None`: todos, como antes de los módulos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modules: Option<crate::modules::ModuleSet>,
}

impl Project {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            name: name.into(),
            mode: Mode::Test,
            equipment: Vec::new(),
            sensors: Vec::new(),
            connections: Vec::new(),
            interlocks: Vec::new(),
            stages: Vec::new(),
            stage_defs: crate::stage::brewing_stages(),
            sequences: Vec::new(),
            roles: Vec::new(),
            users: Vec::new(),
            inventory: Inventory::default(),
            recipes: Vec::new(),
            batches: Vec::new(),
            catalog: crate::catalog::base_catalog(),
            settings: Default::default(),
            instruments: crate::catalog::base_instruments(),
            pipe_classes: crate::piping::base_pipe_classes(),
            drawing: Default::default(),
            electrical: Default::default(),
            experiments: Default::default(),
            formulas: Default::default(),
            costs: Default::default(),
            manufacturing: Default::default(),
            packaging: Default::default(),
            supply: Default::default(),
            transport: Default::default(),
            modules: None,
        }
    }

    /// Si el módulo está encendido; el núcleo siempre.
    pub fn module_on(&self, id: crate::modules::ModuleId) -> bool {
        crate::modules::is_on(self.modules.as_ref(), id)
    }

    pub fn equipment(&self, id: &ElementId) -> Option<&Equipment> {
        self.equipment.iter().find(|e| &e.id == id)
    }

    pub fn equipment_mut(&mut self, id: &ElementId) -> Option<&mut Equipment> {
        self.equipment.iter_mut().find(|e| &e.id == id)
    }

    pub fn sensor(&self, id: &ElementId) -> Option<&Sensor> {
        self.sensors.iter().find(|s| &s.id == id)
    }

    pub fn sequence(&self, id: &ElementId) -> Option<&Sequence> {
        self.sequences.iter().find(|s| &s.id == id)
    }
}

impl Project {
    pub fn recipe(&self, id: &ElementId) -> Option<&Recipe> {
        self.recipes.iter().find(|r| &r.id == id)
    }

    pub fn batch(&self, id: &ElementId) -> Option<&Batch> {
        self.batches.iter().find(|b| &b.id == id)
    }

    /// El lote de producción en curso, si hay uno.
    pub fn open_batch(&self) -> Option<&Batch> {
        self.batches
            .iter()
            .find(|b| b.status == crate::production::BatchStatus::Open)
    }

    pub fn user(&self, id: &crate::event::UserId) -> Option<&User> {
        self.users.iter().find(|u| &u.id == id)
    }

    pub fn role(&self, id: &ElementId) -> Option<&Role> {
        self.roles.iter().find(|r| &r.id == id)
    }
}

impl Project {
    pub fn instrument(&self, id: &ElementId) -> Option<&crate::catalog::InstrumentType> {
        self.instruments.iter().find(|t| &t.id == id)
    }

    /// El tipo de instrumento de un sensor, si lo tiene.
    pub fn instrument_of(&self, s: &Sensor) -> Option<&crate::catalog::InstrumentType> {
        s.instrument.as_ref().and_then(|id| self.instrument(id))
    }
}

impl Project {
    pub fn component(&self, id: &ElementId) -> Option<&ComponentType> {
        self.catalog.iter().find(|t| &t.id == id)
    }

    /// Tipo de un equipo: el suyo, o el primero del catálogo con su modelo.
    pub fn component_of(&self, e: &Equipment) -> Option<&ComponentType> {
        e.component
            .as_ref()
            .and_then(|id| self.component(id))
            .or_else(|| self.catalog.iter().find(|t| t.model == e.kind))
    }
}
