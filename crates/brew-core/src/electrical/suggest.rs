//! Un circuito propuesto para una carga sin circuito: protección normalizada (IEC 60898) de al
//! menos 1,25 veces su corriente, cable que esa protección cuida, y maniobra según la carga
//! (SSR para resistencias, contactor y guardamotor para motores).

use super::{Cable, Circuit, Protection, ProtectionKind, Switching, ampacity_a, load};
use crate::equipment::EquipmentKind;
use crate::id::ElementId;
use crate::project::Project;

/// Corrientes nominales normalizadas, A.
pub const RATINGS_A: [f64; 11] = [
    2.0, 4.0, 6.0, 10.0, 16.0, 20.0, 25.0, 32.0, 40.0, 50.0, 63.0,
];
/// Secciones normalizadas de cobre, mm².
pub const SECTIONS_MM2: [f64; 9] = [1.5, 2.5, 4.0, 6.0, 10.0, 16.0, 25.0, 35.0, 50.0];

/// \`None\` si el equipo no existe o no hay tablero.
pub fn suggest(p: &Project, equipment: &ElementId) -> Option<Circuit> {
    let e = p.equipment(equipment)?;
    let el = &p.electrical;
    let board = el.boards.first()?;
    let supply = el.supply(&board.supply_id)?;
    let (voltage_v, phases) = if supply.phases == 3 && e.power_w.unwrap_or(0.0) <= 3000.0 {
        (supply.voltage_v / 3f64.sqrt(), 1)
    } else {
        (supply.voltage_v, supply.phases)
    };
    let motor = matches!(
        e.kind,
        EquipmentKind::Pump | EquipmentKind::ExhaustFan | EquipmentKind::Chiller
    );
    let mut c = Circuit {
        id: ElementId::new(format!("cto-{}", e.id)),
        tag: el.next_tag("-Q"),
        board_id: board.id.clone(),
        voltage_v: voltage_v.round(),
        phases,
        protection: Protection {
            kind: if motor {
                ProtectionKind::MotorProtector
            } else {
                ProtectionKind::Breaker
            },
            rating_a: 6.0,
            rcd: true,
        },
        switching: match e.kind {
            EquipmentKind::Heater => Switching::Ssr,
            _ if motor => Switching::Contactor,
            _ => Switching::Direct,
        },
        cable: Cable {
            section_mm2: 1.5,
            length_m: 10.0,
        },
        loads: vec![e.id.clone()],
        tripped: false,
    };
    let need = 1.25 * load(p, &c, false).current_a;
    c.protection.rating_a = RATINGS_A
        .iter()
        .copied()
        .find(|r| *r >= need)
        .unwrap_or(63.0);
    c.cable.section_mm2 = SECTIONS_MM2
        .iter()
        .copied()
        .find(|s| ampacity_a(*s, c.phases) >= c.protection.rating_a)
        .unwrap_or(50.0);
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::anchor::tests::with_loose_heater;

    #[test]
    fn a_5_5_kw_heater_gets_a_32_a_breaker_4_mm2_and_an_ssr() {
        let mut p = with_loose_heater();
        if let Some(e) = p.equipment.iter_mut().find(|e| e.id.0 == "eh-1") {
            e.power_w = Some(5500.0);
        }
        p.electrical = crate::electrical::tests::sample(&[], 16.0);
        let c = suggest(&p, &ElementId::new("eh-1"));
        let Some(c) = c else { panic!("sin propuesta") };
        assert_eq!(
            (c.tag.as_str(), c.protection.rating_a, c.cable.section_mm2),
            ("-Q2", 32.0, 4.0)
        );
        assert_eq!(c.switching, Switching::Ssr);
        p.electrical.circuits.push(c);
        assert!(
            crate::electrical::problems(&p).is_empty(),
            "{:?}",
            crate::electrical::problems(&p)
        );
    }
}
