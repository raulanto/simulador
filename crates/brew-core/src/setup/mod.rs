//! Asistente de «Nuevo proyecto», sin interfaz: lo elegido en cada paso (`NewProject`), su
//! validación paso a paso y el armado del proyecto a partir de una plantilla.

mod build;

use serde::{Deserialize, Serialize};

use crate::auth::{Role, User};
use crate::id::ElementId;
use crate::settings::Settings;

pub use build::build;

/// Los pasos del asistente, en orden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    General,
    Template,
    Modules,
    Simulation,
    Plan,
    Catalog,
    Store,
    Users,
    Alerts,
    Summary,
}

impl Step {
    pub const ALL: [Step; 10] = [
        Self::General,
        Self::Template,
        Self::Modules,
        Self::Simulation,
        Self::Plan,
        Self::Catalog,
        Self::Store,
        Self::Users,
        Self::Alerts,
        Self::Summary,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Template => "Plantilla",
            Self::Modules => "Módulos",
            Self::Simulation => "Simulación",
            Self::Plan => "Plano",
            Self::Catalog => "Catálogo",
            Self::Store => "Almacén y lotes",
            Self::Users => "Usuarios y roles",
            Self::Alerts => "Alertas",
            Self::Summary => "Resumen",
        }
    }

    /// Sección de `Settings::problems` que valida este paso.
    fn section(self) -> Option<&'static str> {
        match self {
            Self::General => Some("general"),
            Self::Simulation => Some("simulacion"),
            Self::Plan => Some("plano"),
            Self::Store => Some("almacen"),
            Self::Alerts => Some("alertas"),
            _ => None,
        }
    }
}

/// Qué partes de la plantilla se copian.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parts {
    pub plan: bool,
    pub catalog: bool,
    pub materials: bool,
    pub suppliers: bool,
    pub recipes: bool,
    pub sequences: bool,
    pub interlocks: bool,
}

impl Default for Parts {
    fn default() -> Self {
        Self {
            plan: true,
            catalog: true,
            materials: true,
            suppliers: true,
            recipes: true,
            sequences: true,
            interlocks: true,
        }
    }
}

impl Parts {
    /// Cada parte con su nombre en la interfaz.
    pub fn labeled(&self) -> [(&'static str, &'static str, bool); 7] {
        [
            ("plano", "Plano: equipos, sensores y tuberías", self.plan),
            ("catalogo", "Tipos propios del catálogo", self.catalog),
            ("materiales", "Materiales y existencias", self.materials),
            ("proveedores", "Proveedores", self.suppliers),
            ("recetas", "Recetas", self.recipes),
            ("secuencias", "Secuencias y diagramas", self.sequences),
            ("interbloqueos", "Interbloqueos", self.interlocks),
        ]
    }

    pub fn set(&mut self, key: &str, on: bool) {
        match key {
            "plano" => self.plan = on,
            "catalogo" => self.catalog = on,
            "materiales" => self.materials = on,
            "proveedores" => self.suppliers = on,
            "recetas" => self.recipes = on,
            "secuencias" => self.sequences = on,
            "interbloqueos" => self.interlocks = on,
            _ => {}
        }
    }
}

/// Todo lo que se eligió en el asistente.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NewProject {
    pub name: String,
    pub template: String,
    pub settings: Settings,
    pub parts: Parts,
    /// Tipos del catálogo de la plantilla que se dejan fuera.
    pub skip_types: Vec<ElementId>,
    pub roles: Vec<Role>,
    pub users: Vec<User>,
    /// Módulos encendidos (ADR 0016); `None` deja los de la plantilla.
    pub modules: Option<crate::modules::ModuleSet>,
}

impl NewProject {
    /// Lo que impide pasar de `step`: (campo, motivo).
    pub fn problems(&self, step: Step) -> Vec<(&'static str, String)> {
        let mut out: Vec<(&'static str, String)> = Vec::new();
        match step {
            Step::General if self.name.trim().is_empty() => {
                out.push(("nombre", "el proyecto necesita nombre".into()));
            }
            Step::Template if self.template.is_empty() => {
                out.push(("plantilla", "elige una plantilla".into()));
            }
            Step::Modules => {
                if let Some(m) = &self.modules {
                    out.extend(
                        crate::modules::problems(m)
                            .into_iter()
                            .map(|p| ("modulos", p)),
                    );
                }
            }
            Step::Users => {
                for u in &self.users {
                    if u.name.trim().is_empty() {
                        out.push(("usuarios", "cada usuario necesita nombre".into()));
                    }
                    if !self.roles.iter().any(|r| r.id == u.role) {
                        out.push(("usuarios", format!("{} tiene un rol que no existe", u.name)));
                    }
                }
                let admin = self
                    .roles
                    .iter()
                    .filter(|r| r.permissions.contains(&crate::Permission::ManageUsers))
                    .any(|r| self.users.iter().any(|u| u.role == r.id));
                if !self.users.is_empty() && !admin {
                    out.push(("usuarios", "alguien debe poder gestionar usuarios".into()));
                }
            }
            Step::Summary => {
                for s in Step::ALL.iter().filter(|s| **s != Step::Summary) {
                    out.extend(self.problems(*s));
                }
            }
            _ => {}
        }
        if let Some(section) = step.section() {
            out.extend(
                self.settings
                    .problems()
                    .into_iter()
                    .filter(|p| p.section == section)
                    .map(|p| (p.field, p.text)),
            );
        }
        out
    }
}
