//! Registro de módulos del proyecto (ADR 0016): qué es cada uno, su nivel, de qué depende y
//! qué aporta a la interfaz, la consola, las secuencias, las estadísticas y los permisos.

use serde::{Deserialize, Serialize};

use crate::auth::Permission;
use crate::sequence::StepKind;
use crate::stats::Category;

/// Id estable de un módulo; se guarda en el proyecto en `snake_case`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleId {
    Project,
    Users,
    Log,
    Drawing,
    Process,
    Equipment,
    Sensors,
    Alarms,
    Electrical,
    Materials,
    Simulation,
    Experiments,
    History,
    Formulas,
    Costs,
    Manufacturing,
    Packaging,
    Supply,
    Transport,
}

/// Nivel: el núcleo siempre está activo; los demás se agregan o quitan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Core,
    Base,
    Analysis,
    Plant,
}

impl Tier {
    pub fn label(self) -> &'static str {
        match self {
            Tier::Core => "Núcleo",
            Tier::Base => "Base",
            Tier::Analysis => "Análisis",
            Tier::Plant => "Planta",
        }
    }
}

/// Lo que aporta un módulo; la interfaz y la consola lo ocultan si está apagado.
#[derive(Debug, Clone, Copy)]
pub struct Provides {
    /// Secciones de las barras de iconos (`views::side_panel`, por su id).
    pub sections: &'static [&'static str],
    /// Primera palabra de las órdenes de consola.
    pub console: &'static [&'static str],
    /// Formas del editor de secuencias que solo sirven con el módulo.
    pub steps: &'static [StepKind],
    /// Categorías del reporte de Estadísticas.
    pub stats: &'static [Category],
    pub permissions: &'static [Permission],
    /// Secciones de Configuración del proyecto.
    pub settings: &'static [&'static str],
}

const NOTHING: Provides = Provides {
    sections: &[],
    console: &[],
    steps: &[],
    stats: &[],
    permissions: &[],
    settings: &[],
};

#[derive(Debug, Clone, Copy)]
pub struct ModuleDef {
    pub id: ModuleId,
    pub name: &'static str,
    pub description: &'static str,
    pub tier: Tier,
    /// Sin estos no se activa.
    pub requires: &'static [ModuleId],
    /// Los usa si están, sin exigirlos.
    pub uses: &'static [ModuleId],
    pub provides: Provides,
}

use ModuleId as M;

pub const MODULES: [ModuleDef; 19] = [
    ModuleDef {
        id: M::Project,
        name: "Proyecto",
        description: "Datos generales, guardar, plantillas y configuración.",
        tier: Tier::Core,
        requires: &[],
        uses: &[],
        provides: Provides {
            sections: &["proyectos", "ayuda"],
            settings: &["general"],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Users,
        name: "Usuarios y permisos",
        description: "Personas, roles, permisos y solicitudes de autorización.",
        tier: Tier::Core,
        requires: &[],
        uses: &[],
        provides: Provides {
            sections: &["usuarios", "solicitudes"],
            permissions: &[Permission::ManageUsers, Permission::ManageModules],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Log,
        name: "Bitácora",
        description: "Eventos de todo el proyecto, filtrados por elemento.",
        tier: Tier::Core,
        requires: &[],
        uses: &[],
        provides: NOTHING,
    },
    ModuleDef {
        id: M::Drawing,
        name: "Plano P&ID",
        description: "Hoja, áreas, señales, anotaciones, símbolos y capas.",
        tier: Tier::Core,
        requires: &[],
        uses: &[],
        provides: Provides {
            sections: &["capas", "dibujo", "banco"],
            permissions: &[Permission::EditPlan],
            settings: &["plano"],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Process,
        name: "Proceso y secuencias",
        description: "Etapas, reglas de etapa, secuencias y su editor.",
        tier: Tier::Base,
        requires: &[],
        uses: &[M::Equipment, M::Materials],
        provides: Provides {
            sections: &["proceso", "secuencia"],
            console: &["secuencia", "etapa"],
            stats: &[Category::Entities, Category::Queues, Category::Processes],
            permissions: &[Permission::ForceStage],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Equipment,
        name: "Equipos y tuberías",
        description: "Catálogo de equipos, tuberías normalizadas y tablero.",
        tier: Tier::Base,
        requires: &[],
        uses: &[],
        provides: Provides {
            sections: &["catalogo", "tablero"],
            console: &["encender", "apagar", "falla", "restablecer", "estado"],
            stats: &[Category::Resources],
            permissions: &[Permission::OperateEquipment, Permission::AuthorizeCritical],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Sensors,
        name: "Sensores e instrumentos",
        description: "Instrumentos ISA-5.1, lecturas, diagnóstico y calibración.",
        tier: Tier::Base,
        requires: &[M::Equipment],
        uses: &[],
        provides: Provides {
            console: &["leer", "sensor"],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Alarms,
        name: "Alarmas e interbloqueos",
        description: "Alarmas ISA-18.2 por sensor, interbloqueos y paro.",
        tier: Tier::Base,
        requires: &[M::Sensors],
        uses: &[],
        provides: Provides {
            sections: &["interbloqueos", "alertas"],
            permissions: &[
                Permission::EditAlarms,
                Permission::BypassInterlocks,
                Permission::AcknowledgeAlerts,
            ],
            settings: &["alertas"],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Electrical,
        name: "Eléctrico",
        description: "Acometida, tableros, circuitos y lista de cargas.",
        tier: Tier::Base,
        requires: &[M::Equipment],
        uses: &[],
        provides: NOTHING,
    },
    ModuleDef {
        id: M::Materials,
        name: "Materiales y lotes",
        description: "Almacén, lotes, recetas, lotes de producción y trazabilidad.",
        tier: Tier::Base,
        requires: &[],
        uses: &[],
        provides: Provides {
            sections: &["materiales", "lotes"],
            console: &[
                "stock",
                "recibir",
                "inspeccionar",
                "ajustar",
                "devolver",
                "transferir",
                "lote",
                "traza",
            ],
            stats: &[Category::Inventory],
            permissions: &[
                Permission::ReceiveMaterial,
                Permission::InspectMaterial,
                Permission::AdjustInventory,
                Permission::ManageBatches,
            ],
            settings: &["almacen"],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Simulation,
        name: "Simulación y estadísticas",
        description: "Motor determinista, reporte estilo Arena y KPIs.",
        tier: Tier::Analysis,
        requires: &[],
        uses: &[M::Process, M::Equipment],
        provides: Provides {
            sections: &["estadisticas"],
            console: &["sim", "estadisticas"],
            steps: &[
                StepKind::Create,
                StepKind::Module,
                StepKind::Decide,
                StepKind::Assign,
                StepKind::Record,
                StepKind::Batch,
                StepKind::Separate,
                StepKind::Dispose,
            ],
            settings: &["simulacion"],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Experiments,
        name: "Experimentos",
        description: "Réplicas con semillas, intervalos de confianza y comparación.",
        tier: Tier::Analysis,
        requires: &[M::Simulation],
        uses: &[],
        provides: Provides {
            sections: &["experimentos"],
            console: &["experimento"],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::History,
        name: "Historial",
        description: "Corridas guardadas, tendencias y diferencias entre escenarios.",
        tier: Tier::Analysis,
        requires: &[M::Simulation],
        uses: &[],
        provides: Provides {
            sections: &["historial"],
            console: &["historial"],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Formulas,
        name: "Fórmulas y hojas",
        description: "Variables con nombre, KPIs propios y hojas de cálculo.",
        tier: Tier::Analysis,
        requires: &[],
        uses: &[M::Simulation],
        provides: Provides {
            sections: &["formulas", "hojas"],
            console: &["formula", "variable"],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Costs,
        name: "Costos",
        description: "Tarifas, costo de la corrida y del lote, escenarios y ROI.",
        tier: Tier::Plant,
        requires: &[M::Simulation],
        uses: &[M::Materials, M::Manufacturing],
        provides: Provides {
            sections: &["costos"],
            console: &["costos", "costo"],
            permissions: &[Permission::EditCosts],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Manufacturing,
        name: "Manufactura",
        description: "Fallas, mantenimiento, turnos, ciclo ideal y OEE.",
        tier: Tier::Plant,
        requires: &[M::Equipment, M::Simulation],
        uses: &[],
        provides: Provides {
            sections: &["mantenimiento"],
            console: &["oee", "mantenimiento"],
            stats: &[Category::Oee],
            permissions: &[Permission::Maintenance],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Packaging,
        name: "Envasado",
        description: "Línea de envasado, insumos, cuello de botella y producto terminado.",
        tier: Tier::Plant,
        requires: &[M::Materials, M::Manufacturing],
        uses: &[],
        provides: Provides {
            sections: &["envasado"],
            console: &["envasado"],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Supply,
        name: "Inventario y compras",
        description: "Políticas de reposición, proveedores, órdenes y demanda.",
        tier: Tier::Plant,
        requires: &[M::Materials, M::Simulation],
        uses: &[],
        provides: Provides {
            sections: &["compras"],
            console: &["inventario", "compras"],
            ..NOTHING
        },
    },
    ModuleDef {
        id: M::Transport,
        name: "Logística y transporte",
        description: "Red de rutas, montacargas, AGV, bandas y viajes.",
        tier: Tier::Plant,
        requires: &[M::Supply],
        uses: &[M::Manufacturing],
        provides: Provides {
            sections: &["transporte"],
            console: &["flota", "rutas"],
            steps: &[StepKind::Transport],
            stats: &[Category::Transport],
            ..NOTHING
        },
    },
];

pub fn def(id: ModuleId) -> &'static ModuleDef {
    // El registro está en el orden de `ModuleId`; la prueba `registry_in_order` lo vigila.
    &MODULES[id as usize]
}

impl ModuleId {
    pub fn name(self) -> &'static str {
        def(self).name
    }

    pub fn tier(self) -> Tier {
        def(self).tier
    }

    pub fn is_core(self) -> bool {
        self.tier() == Tier::Core
    }

    pub fn all() -> impl Iterator<Item = ModuleId> {
        MODULES.iter().map(|d| d.id)
    }
}

/// El módulo que aporta una sección de las barras, si alguno la declara.
pub fn owner_of_section(section: &str) -> Option<ModuleId> {
    MODULES
        .iter()
        .find(|d| d.provides.sections.contains(&section))
        .map(|d| d.id)
}

/// El módulo que aporta una orden de consola, si alguno la declara.
pub fn owner_of_command(verb: &str) -> Option<ModuleId> {
    MODULES
        .iter()
        .find(|d| d.provides.console.contains(&verb))
        .map(|d| d.id)
}

pub fn owner_of_step(kind: StepKind) -> Option<ModuleId> {
    MODULES
        .iter()
        .find(|d| d.provides.steps.contains(&kind))
        .map(|d| d.id)
}

pub fn owner_of_category(c: Category) -> Option<ModuleId> {
    MODULES
        .iter()
        .find(|d| d.provides.stats.contains(&c))
        .map(|d| d.id)
}
