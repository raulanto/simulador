//! Tuberías normalizadas (ADR 0003): servicio y color (ISO 20560-1), materiales y uniones,
//! dimensiones por norma, clases de tubería, especificación y designación de cada línea,
//! recorrido, hidráulica, problemas que se pueden introducir y validaciones de diseño.

pub mod autoroute;
pub mod check;
mod class;
mod fault;
mod fitting;
pub mod hydraulics;
mod line;
pub mod list;
mod material;
mod observe;
mod reducer;
pub mod route;
mod service;
mod size;

pub use check::{DesignProblem, Level};
pub use class::{PipeClass, base_pipe_classes, default_class};
pub use fault::{PipeCommand, PipeFault, ScheduledFault};
pub use fitting::Fitting;
pub use line::{InlineFitting, Insulation, PipeSpec};
pub use list::{LineRow, line_list, to_csv};
pub use material::{Finish, Joint, Material};
pub use observe::{Observation, PipeObservation};
pub use service::{ColorGroup, Service};
pub use size::DimStandard;

use crate::connection::Connection;
use crate::id::ElementId;
use crate::project::Project;

/// Lo que define la hidráulica de una línea, listo para calcular.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineData {
    pub line: hydraulics::Line,
    pub fluid: hydraulics::Fluid,
    pub service: Service,
    /// Diámetro interior nominal (sin ensuciamiento), mm.
    pub inner_mm: f64,
    pub volume_l: f64,
    pub pn_bar: f64,
    pub wave_speed: f64,
    pub insulation: Insulation,
}

impl Project {
    pub fn pipe_class(&self, id: &ElementId) -> Option<&PipeClass> {
        self.pipe_classes.iter().find(|c| &c.id == id)
    }

    /// Designación de la línea, si tiene especificación.
    pub fn designation(&self, c: &Connection) -> Option<String> {
        let s = c.spec.as_ref()?;
        Some(s.designation(self.pipe_class(&s.class_id)))
    }

    /// Datos de cálculo de una línea; sin especificación o con clase desconocida, `None`.
    pub fn line_data(&self, c: &Connection) -> Option<LineData> {
        let s = c.spec.as_ref()?;
        let class = self.pipe_class(&s.class_id)?;
        let inner_mm = class.standard.inner_mm(s.dn)?;
        let r = route::info(self, c)?;
        let (e90, e45) = (f64::from(r.elbows_90), f64::from(r.elbows_45));
        let k_sum = s.fittings_k() + e90 * Fitting::Elbow90.k() + e45 * Fitting::Elbow45.k();
        let d_m = inner_mm / 1000.0;
        let length_m = r.length_mm / 1000.0;
        Some(LineData {
            line: hydraulics::Line {
                d_m,
                length_m,
                roughness_m: class.material.roughness_mm() / 1000.0,
                k_sum,
                rise_m: r.rise_mm / 1000.0,
            },
            fluid: hydraulics::Fluid {
                density: s.service.density(),
                viscosity: s.service.viscosity(),
            },
            service: s.service,
            inner_mm,
            volume_l: hydraulics::volume_l(d_m, length_m),
            pn_bar: class.pn,
            wave_speed: class.material.wave_speed(),
            insulation: s.insulation,
        })
    }
}
