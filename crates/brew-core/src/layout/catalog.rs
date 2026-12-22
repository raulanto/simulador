use crate::catalog::ComponentType;
use crate::equipment::{Equipment, EquipmentKind, EquipmentState};
use crate::id::ElementId;
use crate::project::Project;
use crate::units::{PositionMm, SizeMm};

/// Lo que trae un equipo nuevo al sacarlo del catálogo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CatalogEntry {
    pub kind: EquipmentKind,
    /// Prefijo de la etiqueta, por ejemplo `TK`.
    pub prefix: &'static str,
    pub size: SizeMm,
    pub power_w: Option<f64>,
    /// Puertos de fluido extra, además de entrada y salida.
    pub extra_inputs: &'static [&'static str],
    pub extra_outputs: &'static [&'static str],
    pub has_flow: bool,
}

const fn entry(
    kind: EquipmentKind,
    prefix: &'static str,
    width: f64,
    height: f64,
    power_w: Option<f64>,
    has_flow: bool,
) -> CatalogEntry {
    CatalogEntry {
        kind,
        prefix,
        size: SizeMm { width, height },
        power_w,
        extra_inputs: &[],
        extra_outputs: &[],
        has_flow,
    }
}

pub const CATALOG: [CatalogEntry; 11] = {
    use EquipmentKind::*;
    let mut fermenter = entry(Fermenter, "FV", 500.0, 800.0, None, true);
    fermenter.extra_inputs = &["glycol_in"];
    fermenter.extra_outputs = &["glycol_out"];
    let mut bright = entry(BrightTank, "BT", 450.0, 700.0, None, true);
    bright.extra_inputs = &["co2_in"];
    [
        entry(Tank, "TK", 450.0, 550.0, None, true),
        entry(HeatExchanger, "HX", 250.0, 300.0, None, true),
        fermenter,
        bright,
        entry(Pump, "P", 200.0, 150.0, Some(60.0), true),
        entry(Heater, "EH", 250.0, 100.0, Some(5500.0), false),
        entry(ExhaustFan, "EF", 250.0, 150.0, Some(120.0), false),
        entry(Sparger, "DS", 150.0, 150.0, None, false),
        entry(Chiller, "CH", 400.0, 300.0, Some(700.0), true),
        entry(Valve, "XV", 120.0, 120.0, None, true),
        entry(Generic, "X", 150.0, 120.0, None, true),
    ]
};

impl CatalogEntry {
    pub fn of(kind: EquipmentKind) -> &'static CatalogEntry {
        use EquipmentKind::*;
        let ix = match kind {
            Tank => 0,
            HeatExchanger => 1,
            Fermenter => 2,
            BrightTank => 3,
            Pump => 4,
            Heater => 5,
            ExhaustFan => 6,
            Sparger => 7,
            Chiller => 8,
            Valve => 9,
            Generic => 10,
        };
        &CATALOG[ix]
    }

    #[cfg(test)]
    pub(crate) fn ports(&self) -> Vec<crate::connection::Port> {
        use crate::connection::{Port, PortDirection, PortKind};
        let port = |id: &str, direction| Port {
            id: id.into(),
            kind: PortKind::Fluid,
            direction,
            dn: None,
        };
        let mut ports = Vec::new();
        if self.has_flow {
            ports.push(port("in", PortDirection::In));
            ports.push(port("out", PortDirection::Out));
        }
        ports.extend(
            self.extra_inputs
                .iter()
                .map(|id| port(id, PortDirection::In)),
        );
        ports.extend(
            self.extra_outputs
                .iter()
                .map(|id| port(id, PortDirection::Out)),
        );
        ports
    }
}

/// Siguiente etiqueta libre del prefijo: `P-202` existe → `P-203`; sin ninguno → `P-101`.
pub(crate) fn next_tag(project: &Project, prefix: &str) -> String {
    let lead = format!("{prefix}-");
    let n = project
        .equipment
        .iter()
        .filter_map(|e| e.tag.strip_prefix(&lead)?.parse::<u32>().ok())
        .max()
        .map_or(101, |n| n + 1);
    format!("{prefix}-{n}")
}

/// Un equipo nuevo del tipo de catálogo `ty`, apagado, con etiqueta e id libres.
pub fn new_equipment(project: &Project, ty: &ComponentType, position: PositionMm) -> Equipment {
    let tag = next_tag(project, &ty.prefix);
    Equipment {
        id: ElementId::new(tag.to_lowercase()),
        tag,
        kind: ty.model,
        component: Some(ty.id.clone()),
        position,
        size: ty.size,
        state: EquipmentState::Off,
        power_w: ty.power_w,
        ports: ty.ports(),
        mounted_on: None,
        style: Default::default(),
        constraints: None,
        requires_authorization: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_is_in_the_catalog_once() {
        for e in &CATALOG {
            assert_eq!(CatalogEntry::of(e.kind).prefix, e.prefix);
            assert_eq!(CATALOG.iter().filter(|o| o.kind == e.kind).count(), 1);
        }
    }

    fn ty(kind: EquipmentKind) -> ComponentType {
        crate::catalog::base_catalog()
            .into_iter()
            .find(|t| t.model == kind)
            .unwrap_or_else(|| panic!("{kind:?}"))
    }

    #[test]
    fn new_equipment_takes_next_free_tag() {
        let mut p = Project::new("x");
        let at = PositionMm { x: 0.0, y: 0.0 };
        let first = new_equipment(&p, &ty(EquipmentKind::Pump), at);
        assert_eq!(first.tag, "P-101");
        assert_eq!(first.id, ElementId::new("p-101"));
        p.equipment.push(first);
        p.equipment
            .push(new_equipment(&p, &ty(EquipmentKind::Pump), at));
        assert_eq!(p.equipment[1].tag, "P-102");
        let fv = new_equipment(&p, &ty(EquipmentKind::Fermenter), at);
        assert_eq!(fv.ports.len(), 4);
        assert!(
            new_equipment(&p, &ty(EquipmentKind::Heater), at)
                .ports
                .is_empty()
        );
    }
}
