//! Anclaje: lo que se monta en un recipiente (resistencia, extractor, difusor) va anclado a su
//! anfitrión (`Equipment::mounted_on`). Así el plano dice dónde se aplica cada cosa, lo anclado
//! sigue al anfitrión y el motor sabe qué recipiente calienta o airea. Lo que va en una tubería
//! (válvulas, sensores en línea) ya queda anclado al partir la línea o con `Sensor::pipe`.

use super::{Equipment, EquipmentKind};
use crate::id::ElementId;
use crate::project::Project;

impl EquipmentKind {
    /// Se monta en un recipiente y no tiene sentido suelto.
    pub fn mountable(self) -> bool {
        matches!(self, Self::Heater | Self::ExhaustFan | Self::Sparger)
    }

    /// Puede llevar equipos montados.
    pub fn can_host(self) -> bool {
        matches!(self, Self::Tank | Self::Fermenter | Self::BrightTank)
    }
}

fn contains(host: &Equipment, (x, y): (f64, f64)) -> bool {
    let (p, s) = (host.position, host.size);
    x >= p.x && x <= p.x + s.width && y >= p.y && y <= p.y + s.height
}

/// El recipiente bajo el centro de `e`, si `e` se puede anclar (el más chico si se enciman).
pub fn host_under(p: &Project, e: &Equipment) -> Option<ElementId> {
    if !e.kind.mountable() {
        return None;
    }
    let center = (
        e.position.x + e.size.width / 2.0,
        e.position.y + e.size.height / 2.0,
    );
    p.equipment
        .iter()
        .filter(|h| h.id != e.id && h.kind.can_host() && contains(h, center))
        .min_by(|a, b| {
            let area = |h: &Equipment| h.size.width * h.size.height;
            area(a).total_cmp(&area(b))
        })
        .map(|h| h.id.clone())
}

/// Lo que debería ir anclado y no lo está, con el aviso.
pub fn problems(p: &Project) -> Vec<(ElementId, String, String)> {
    p.equipment
        .iter()
        .filter(|e| e.kind.mountable() && e.mounted_on.is_none())
        .map(|e| {
            let hint = match host_under(p, e) {
                Some(h) => format!(
                    "; está sobre {}: arrástralo un poco o ánclalo en el inspector",
                    p.equipment(&h).map_or(h.0.clone(), |h| h.tag.clone())
                ),
                None => "; arrástralo sobre su recipiente o elígelo en el inspector".into(),
            };
            (
                e.id.clone(),
                e.tag.clone(),
                format!("{} sin anclar a un recipiente{hint}", e.kind.label()),
            )
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::equipment::EquipmentState;
    use crate::test_support::{equipment, project};

    /// `project()` con la resistencia EH-1 suelta en el centro de TK-101.
    pub(crate) fn with_loose_heater() -> Project {
        let mut p = project();
        let tank = p.equipment[0].clone();
        let mut h = equipment("eh-1", EquipmentKind::Heater, EquipmentState::Off, vec![]);
        h.position.x = tank.position.x + tank.size.width / 2.0 - h.size.width / 2.0;
        h.position.y = tank.position.y + tank.size.height / 2.0 - h.size.height / 2.0;
        p.equipment.push(h);
        p
    }

    #[test]
    fn a_heater_inside_a_tank_finds_it_and_a_loose_one_is_reported() {
        let mut p = with_loose_heater();
        let h = p.equipment[2].clone();
        assert_eq!(host_under(&p, &h), Some(ElementId::new("tk-101")));
        assert!(problems(&p).iter().any(|(id, ..)| id == &h.id));
        p.equipment[2].mounted_on = Some(ElementId::new("tk-101"));
        assert!(problems(&p).is_empty());
    }
}
