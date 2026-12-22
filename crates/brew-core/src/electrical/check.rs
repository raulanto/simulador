//! Validaciones de la capa eléctrica: carga sin circuito, tensión o fases que no da la
//! acometida, protección chica para la carga, cable que la protección no cuida, caída de
//! tensión alta y referencias rotas.

use super::{Electrical, load};
use crate::id::ElementId;
use crate::project::Project;

/// Caída de tensión máxima recomendada en un circuito de fuerza (IEC 60364-5-52, G.52.1), %.
const MAX_DROP_PCT: f64 = 5.0;

/// \`(elemento, designación, mensaje)\`. Sin capa eléctrica no revisa nada.
pub fn problems(p: &Project) -> Vec<(ElementId, String, String)> {
    let el: &Electrical = &p.electrical;
    let mut out = Vec::new();
    if el.is_empty() {
        return out;
    }
    for e in &p.equipment {
        if e.power_w.is_some_and(|w| w > 0.0) && el.circuit_of(&e.id).is_none() {
            out.push((
                e.id.clone(),
                e.tag.clone(),
                "carga sin circuito: nadie la alimenta ni la protege".into(),
            ));
        }
    }
    for b in &el.boards {
        if el.supply(&b.supply_id).is_none() {
            out.push((
                b.id.clone(),
                b.tag.clone(),
                "el tablero no tiene acometida".into(),
            ));
        }
    }
    for c in &el.circuits {
        let mut say = |m: String| out.push((c.id.clone(), c.tag.clone(), m));
        let supply = el.board(&c.board_id).and_then(|b| el.supply(&b.supply_id));
        match supply {
            None => say("el circuito no cuelga de un tablero con acometida".into()),
            Some(s) => {
                let phase_v = if s.phases == 3 {
                    s.voltage_v / 3f64.sqrt()
                } else {
                    s.voltage_v
                };
                let ok_v = (c.voltage_v - s.voltage_v).abs() < 1.0
                    || (s.phases == 3 && (c.voltage_v - phase_v).abs() < 5.0);
                if !ok_v {
                    say(format!(
                        "tensión incompatible: el circuito es de {:.0} V y la acometida {} da {:.0} V",
                        c.voltage_v, s.tag, s.voltage_v
                    ));
                }
                if c.phases > s.phases {
                    say(format!(
                        "pide 3 fases y la acometida {} es monofásica",
                        s.tag
                    ));
                }
            }
        }
        for id in &c.loads {
            if p.equipment(id).is_none() {
                say(format!("la carga {id} ya no existe"));
            }
        }
        let l = load(p, c, false);
        if l.current_a > c.protection.rating_a {
            say(format!(
                "protección insuficiente: la carga pide {:.1} A y la protección es de {:.0} A",
                l.current_a, c.protection.rating_a
            ));
        }
        if c.protection.rating_a > l.ampacity_a {
            say(format!(
                "el cable de {} mm² aguanta {:.0} A y la protección es de {:.0} A: no lo cuida",
                c.cable.section_mm2, l.ampacity_a, c.protection.rating_a
            ));
        }
        if l.drop_pct > MAX_DROP_PCT {
            say(format!(
                "caída de tensión de {:.1} % (más de {MAX_DROP_PCT} %)",
                l.drop_pct
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::anchor::tests::with_loose_heater;

    #[test]
    fn unpowered_loads_small_protection_and_wrong_voltage_are_reported() {
        let mut p = with_loose_heater();
        if let Some(e) = p.equipment.iter_mut().find(|e| e.id.0 == "eh-1") {
            e.power_w = Some(5500.0);
        }
        assert!(problems(&p).is_empty(), "sin capa eléctrica no se revisa");
        p.electrical = crate::electrical::tests::sample(&[], 16.0);
        let text = |p: &Project| {
            problems(p)
                .into_iter()
                .map(|x| x.2)
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert!(text(&p).contains("carga sin circuito"));
        p.electrical.circuits[0].loads.push(ElementId::new("eh-1"));
        assert!(text(&p).contains("protección insuficiente"));
        p.electrical.circuits[0].protection.rating_a = 25.0;
        assert!(problems(&p).is_empty(), "{}", text(&p));
        p.electrical.circuits[0].voltage_v = 120.0;
        assert!(text(&p).contains("tensión incompatible"));
        p.electrical.circuits[0].voltage_v = 240.0;
        p.electrical.circuits[0].protection.rating_a = 32.0;
        assert!(text(&p).contains("no lo cuida"));
    }
}
