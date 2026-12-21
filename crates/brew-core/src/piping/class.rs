//! Clase de tubería («pipe class»): material, norma de dimensiones, PN, rango de temperatura,
//! acabado y unión por defecto. Las líneas eligen una y un DN de su norma.

use serde::{Deserialize, Serialize};

use super::{DimStandard, Finish, Joint, Material, Service};
use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PipeClass {
    pub id: ElementId,
    /// Código corto de la designación, por ejemplo «SS316L».
    pub code: String,
    pub name: String,
    pub material: Material,
    pub standard: DimStandard,
    pub joint: Joint,
    /// Presión nominal PN (EN 1333), bar.
    pub pn: f64,
    pub min_temp_c: f64,
    pub max_temp_c: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish: Option<Finish>,
}

impl PipeClass {
    /// Problemas de la clase, con el campo que los causa.
    pub fn problems(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        if self.id.0.trim().is_empty() {
            out.push(("id", "falta el id".into()));
        }
        if self.code.trim().is_empty() {
            out.push(("code", "falta el código de la designación".into()));
        }
        if self.name.trim().is_empty() {
            out.push(("name", "falta el nombre".into()));
        }
        if !(self.pn.is_finite() && self.pn > 0.0) {
            out.push(("pn", "la PN va de 1 bar en adelante".into()));
        }
        if !(self.min_temp_c.is_finite() && self.max_temp_c.is_finite())
            || self.min_temp_c >= self.max_temp_c
        {
            out.push(("temp", "la mínima debe ser menor que la máxima".into()));
        }
        let (lo, hi) = self.material.temp_range_c();
        if self.max_temp_c > hi || self.min_temp_c < lo {
            out.push(("temp", format!("el material admite de {lo} a {hi} °C")));
        }
        out
    }

    /// Por qué no sirve para la línea, si no sirve.
    pub fn unfit(&self, service: Service, temp_c: f64) -> Option<String> {
        if let Some(why) = self.material.unfit_for(service) {
            return Some(why.into());
        }
        (temp_c < self.min_temp_c || temp_c > self.max_temp_c).then(|| {
            format!(
                "{temp_c} °C fuera de la clase {} ({} a {} °C)",
                self.code, self.min_temp_c, self.max_temp_c
            )
        })
    }
}

#[allow(clippy::too_many_arguments)] // una fila de la tabla de clases base
fn class(
    id: &str,
    code: &str,
    name: &str,
    material: Material,
    standard: DimStandard,
    joint: Joint,
    pn: f64,
    temps: (f64, f64),
    finish: Option<Finish>,
) -> PipeClass {
    PipeClass {
        id: ElementId::new(id),
        code: code.into(),
        name: name.into(),
        material,
        standard,
        joint,
        pn,
        min_temp_c: temps.0,
        max_temp_c: temps.1,
        finish,
    }
}

/// Clases de fábrica: sanitaria para producto, utilidades, agua de red, glicol y manguera.
pub fn base_pipe_classes() -> Vec<PipeClass> {
    vec![
        class(
            "pc-ss316l-san",
            "SS316L",
            "Sanitaria 316L tri-clamp",
            Material::Ss316L,
            DimStandard::Din11850S2,
            Joint::TriClamp,
            10.0,
            (-10.0, 140.0),
            Some(Finish::Sf1),
        ),
        class(
            "pc-ss304-ut",
            "SS304",
            "Utilidades 304 soldada",
            Material::Ss304,
            DimStandard::Iso1127,
            Joint::Welded,
            16.0,
            (-20.0, 180.0),
            None,
        ),
        class(
            "pc-pvc-agua",
            "PVC",
            "Agua de red PVC-U",
            Material::Pvc,
            DimStandard::Pvc1452,
            Joint::Threaded,
            10.0,
            (0.0, 45.0),
            None,
        ),
        class(
            "pc-pp-glicol",
            "PP",
            "Glicol PP-R",
            Material::Pp,
            DimStandard::Pvc1452,
            Joint::Welded,
            10.0,
            (-10.0, 80.0),
            None,
        ),
        class(
            "pc-gas-304",
            "SS304G",
            "Gases 304 roscada",
            Material::Ss304,
            DimStandard::AsmeB3619Sch10S,
            Joint::Threaded,
            16.0,
            (-20.0, 120.0),
            None,
        ),
    ]
}

/// La clase base que conviene a un servicio.
pub fn default_class(service: Service) -> &'static str {
    match service {
        Service::Water => "pc-pvc-agua",
        Service::Glycol => "pc-pp-glicol",
        Service::Co2 | Service::Air => "pc-gas-304",
        Service::Steam | Service::HotWater => "pc-ss304-ut",
        Service::Wort | Service::Beer | Service::Cip => "pc-ss316l-san",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_classes_are_valid_and_cover_every_service() {
        let base = base_pipe_classes();
        for c in &base {
            assert!(c.problems().is_empty(), "{}: {:?}", c.code, c.problems());
        }
        for s in Service::ALL {
            let c = base.iter().find(|c| c.id.0 == default_class(s));
            assert!(c.is_some_and(|c| c.unfit(s, s.temp_c()).is_none()), "{s:?}");
        }
    }
}
