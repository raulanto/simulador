//! El plano como documento de instrumentación (P&ID, ADR 0006): áreas ISA-88, hoja normalizada
//! con marco, zonas y cuadro de rotulación, líneas de señal ISA-5.1, anotaciones, guías,
//! numeración por área, validación de nomenclatura y leyenda generada del proyecto.

mod annotation;
mod area;
mod check;
mod legend;
pub mod library;
mod nomenclature;
mod numbering;
mod sheet;
mod signal;
mod svg;

pub use annotation::{Annotation, AnnotationKind};
pub use area::{Area, AreaLevel, polygon_area_m2};
pub use check::problem as drawing_problem;
pub use legend::{LegendRow, legend, legend_csv};
pub use nomenclature::{NameProblem, problems as name_problems};
pub use numbering::{Renumber, renumber, split_tag};
pub use sheet::{
    MARGIN, MARGIN_LEFT, Orientation, Revision, Sheet, SheetSize, TITLE_W, TitleBlock,
};
pub use signal::{SignalKind, SignalLine};
pub use svg::to_svg;

use serde::{Deserialize, Serialize};

/// Guía de dibujo: una línea vertical (x) u horizontal (y) en mm a la que se ajusta lo que se
/// arrastra.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Guide {
    pub vertical: bool,
    pub at_mm: f64,
}

/// Todo lo que el plano dibuja además de equipos, sensores y tuberías (esquema 15).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Drawing {
    pub areas: Vec<Area>,
    pub annotations: Vec<Annotation>,
    pub signals: Vec<SignalLine>,
    pub guides: Vec<Guide>,
    pub sheet: Sheet,
    /// Equipos puestos a mano en un área (equipo, área): mandan sobre la posición.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assigned: Vec<(crate::ElementId, crate::ElementId)>,
}

impl Drawing {
    pub fn area(&self, id: &crate::ElementId) -> Option<&Area> {
        self.areas.iter().find(|a| &a.id == id)
    }

    /// Id libre con ese prefijo: `area-001`, `nota-002`…
    pub fn next_id(&self, prefix: &str) -> crate::ElementId {
        let taken = |id: &str| {
            self.areas.iter().any(|a| a.id.0 == id)
                || self.annotations.iter().any(|a| a.id.0 == id)
                || self.signals.iter().any(|s| s.id.0 == id)
        };
        (1..)
            .map(|n| format!("{prefix}-{n:03}"))
            .find(|id| !taken(id))
            .map(crate::ElementId::new)
            .unwrap_or_else(|| crate::ElementId::new(prefix))
    }
}
