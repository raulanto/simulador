//! Especificación de una línea: número, servicio, clase, DN, uniones, aislamiento, condiciones
//! de diseño y de operación, accesorios y recorrido. La designación sale de aquí.

use serde::{Deserialize, Serialize};

use super::{Fitting, Joint, PipeClass, Service};
use crate::id::ElementId;
use crate::units::PositionMm;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Insulation {
    #[default]
    None,
    /// Conservación de calor.
    Hot,
    /// Frío, con barrera de vapor.
    Cold,
    /// Protección personal.
    Personal,
}

impl Insulation {
    pub const ALL: [Self; 4] = [Self::None, Self::Hot, Self::Cold, Self::Personal];

    /// Letra de la designación.
    pub fn code(self) -> &'static str {
        match self {
            Self::None => "N",
            Self::Hot => "H",
            Self::Cold => "C",
            Self::Personal => "P",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Sin aislamiento",
            Self::Hot => "Caliente (conservación)",
            Self::Cold => "Frío (con barrera de vapor)",
            Self::Personal => "Protección personal",
        }
    }
}

/// Accesorios iguales en la línea.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InlineFitting {
    pub fitting: Fitting,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PipeSpec {
    /// Número de la línea dentro de su servicio.
    pub number: u32,
    pub service: Service,
    pub class_id: ElementId,
    /// Diámetro nominal (ISO 6708).
    pub dn: u16,
    /// Uniones de cada extremo; `None` usa la de la clase.
    pub joint_from: Option<Joint>,
    pub joint_to: Option<Joint>,
    pub insulation: Insulation,
    /// Espesor del aislamiento, mm.
    pub insulation_mm: f64,
    /// Traceado eléctrico o con vapor.
    pub traced: bool,
    /// Pendiente de drenaje, %.
    pub slope_pct: f64,
    /// Presión manométrica de diseño, bar.
    pub design_bar: f64,
    pub design_temp_c: f64,
    pub operating_bar: f64,
    pub operating_temp_c: f64,
    pub fittings: Vec<InlineFitting>,
    /// Quiebres del recorrido, en mm del plano, entre los dos extremos.
    pub waypoints: Vec<PositionMm>,
    /// Elevación de cada extremo sobre el piso, mm.
    pub elevation_from_mm: f64,
    pub elevation_to_mm: f64,
    /// Puente dibujado en los cruces con otras líneas.
    pub crossing_marked: bool,
}

impl Default for PipeSpec {
    fn default() -> Self {
        Self::for_service(Service::default())
    }
}

impl PipeSpec {
    /// Una línea nueva con la clase base del servicio y DN 25 (DN 15 en gases).
    pub fn for_service(service: Service) -> Self {
        Self {
            number: 0,
            service,
            class_id: ElementId::new(super::default_class(service)),
            dn: if service.is_gas() { 15 } else { 25 },
            joint_from: None,
            joint_to: None,
            insulation: Insulation::None,
            insulation_mm: 0.0,
            traced: false,
            slope_pct: if service.hygienic() { 1.0 } else { 0.0 },
            design_bar: 6.0,
            design_temp_c: service.temp_c().max(20.0) + 10.0,
            operating_bar: 1.0,
            operating_temp_c: service.temp_c(),
            fittings: vec![],
            waypoints: vec![],
            elevation_from_mm: 500.0,
            elevation_to_mm: 500.0,
            crossing_marked: false,
        }
    }

    /// «DN25-MOS-003-SS316L-N»: DN, servicio, número, clase y aislamiento.
    pub fn designation(&self, class: Option<&PipeClass>) -> String {
        format!(
            "DN{}-{}-{:03}-{}-{}",
            self.dn,
            self.service.code(),
            self.number,
            class.map_or("?", |c| c.code.as_str()),
            self.insulation.code()
        )
    }

    /// «DN25-MOS-003», sin clase ni aislamiento.
    pub fn short(&self) -> String {
        format!("DN{}-{}-{:03}", self.dn, self.service.code(), self.number)
    }

    /// Suma de K de los accesorios declarados (sin los codos del recorrido).
    pub fn fittings_k(&self) -> f64 {
        self.fittings
            .iter()
            .map(|f| f.fitting.k() * f64::from(f.count))
            .sum()
    }

    pub fn joints(&self, class: &PipeClass) -> (Joint, Joint) {
        (
            self.joint_from.unwrap_or(class.joint),
            self.joint_to.unwrap_or(class.joint),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::piping::base_pipe_classes;

    #[test]
    fn designation_follows_the_line_data() {
        let mut s = PipeSpec::for_service(Service::Wort);
        s.number = 3;
        let classes = base_pipe_classes();
        let class = classes.iter().find(|c| c.id == s.class_id);
        assert_eq!(s.designation(class), "DN25-MOS-003-SS316L-N");
        s.insulation = Insulation::Hot;
        assert_eq!(s.designation(None), "DN25-MOS-003-?-H");
    }
}
