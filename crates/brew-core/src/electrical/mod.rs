//! Capa eléctrica normalizada (esquema 17): acometida, tableros, circuitos con su protección,
//! su elemento de maniobra y su cable, y las cargas (equipos) que alimenta cada uno.
//! Designaciones IEC 81346-2 (\`-XD\` acometida, \`-A\` tablero, \`-Q\` protección, \`-K\` relé o
//! contactor, \`-T\` variador, \`-W\` cable); símbolos IEC 60617 en el banco. Unidades del SI:
//! V, A, W, mm², m.

mod calc;
mod check;
mod suggest;

pub use calc::{CircuitLoad, ampacity_a, load};
pub use check::problems;
pub use suggest::{RATINGS_A, SECTIONS_MM2, suggest};

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

/// Lo eléctrico del proyecto. Vacío: no se revisa ni restringe nada (proyectos viejos).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Electrical {
    #[serde(default)]
    pub supplies: Vec<Supply>,
    #[serde(default)]
    pub boards: Vec<Board>,
    #[serde(default)]
    pub circuits: Vec<Circuit>,
}

/// Acometida: de dónde llega la energía.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Supply {
    pub id: ElementId,
    /// IEC 81346: \`-XD1\`.
    pub tag: String,
    /// Tensión entre fases (o fase y neutro si es monofásica), V.
    pub voltage_v: f64,
    /// 1 o 3.
    pub phases: u8,
    pub frequency_hz: f64,
    /// Corriente máxima contratada o del interruptor general, A.
    pub max_a: f64,
}

/// Tablero o centro de control de motores.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub id: ElementId,
    /// IEC 81346: \`-A1\`.
    pub tag: String,
    pub name: String,
    pub supply_id: ElementId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProtectionKind {
    /// Interruptor termomagnético (IEC 60898 / 60947-2).
    Breaker,
    Fuse,
    /// Guardamotor (IEC 60947-4-1).
    MotorProtector,
}

impl ProtectionKind {
    pub const ALL: [Self; 3] = [Self::Breaker, Self::Fuse, Self::MotorProtector];

    pub fn label(self) -> &'static str {
        match self {
            Self::Breaker => "Termomagnético",
            Self::Fuse => "Fusible",
            Self::MotorProtector => "Guardamotor",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Protection {
    pub kind: ProtectionKind,
    /// Corriente nominal In, A.
    pub rating_a: f64,
    /// Diferencial (RCD) de 30 mA en el mismo circuito.
    #[serde(default)]
    pub rcd: bool,
}

/// Lo que enciende y apaga la carga.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Switching {
    /// Directo: la protección es el único elemento.
    Direct,
    Contactor,
    /// Relé de estado sólido (resistencias con control proporcional).
    Ssr,
    /// Variador de frecuencia.
    Vfd,
}

impl Switching {
    pub const ALL: [Self; 4] = [Self::Direct, Self::Contactor, Self::Ssr, Self::Vfd];

    pub fn label(self) -> &'static str {
        match self {
            Self::Direct => "Directo",
            Self::Contactor => "Contactor",
            Self::Ssr => "Relé de estado sólido (SSR)",
            Self::Vfd => "Variador (VFD)",
        }
    }

    /// Letra IEC 81346-2 del elemento.
    pub fn letter(self) -> &'static str {
        match self {
            Self::Direct => "",
            Self::Contactor | Self::Ssr => "K",
            Self::Vfd => "T",
        }
    }
}

/// Cable de cobre con aislamiento de PVC.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Cable {
    pub section_mm2: f64,
    pub length_m: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Circuit {
    pub id: ElementId,
    /// IEC 81346: la protección, \`-Q1\`.
    pub tag: String,
    pub board_id: ElementId,
    /// Tensión del circuito, V.
    pub voltage_v: f64,
    pub phases: u8,
    pub protection: Protection,
    pub switching: Switching,
    pub cable: Cable,
    /// Equipos que alimenta.
    pub loads: Vec<ElementId>,
    /// La protección disparó: el circuito queda sin tensión hasta rearmarlo.
    #[serde(default)]
    pub tripped: bool,
}

/// Órdenes en marcha sobre un circuito (solo modo prueba).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ElectricalCommand {
    /// Simula el disparo de la protección.
    Trip { circuit_id: ElementId },
    /// Rearma la protección.
    Reset { circuit_id: ElementId },
}

impl ElectricalCommand {
    pub fn subject(&self) -> &ElementId {
        match self {
            Self::Trip { circuit_id } | Self::Reset { circuit_id } => circuit_id,
        }
    }
}

impl Electrical {
    pub fn is_empty(&self) -> bool {
        self.supplies.is_empty() && self.boards.is_empty() && self.circuits.is_empty()
    }

    pub fn circuit(&self, id: &ElementId) -> Option<&Circuit> {
        self.circuits.iter().find(|c| &c.id == id)
    }

    pub fn board(&self, id: &ElementId) -> Option<&Board> {
        self.boards.iter().find(|b| &b.id == id)
    }

    pub fn supply(&self, id: &ElementId) -> Option<&Supply> {
        self.supplies.iter().find(|s| &s.id == id)
    }

    /// El circuito que alimenta un equipo.
    pub fn circuit_of(&self, equipment: &ElementId) -> Option<&Circuit> {
        self.circuits.iter().find(|c| c.loads.contains(equipment))
    }

    /// Si el equipo tiene tensión: sin capa eléctrica o sin circuito, sí (no se modela); con
    /// circuito, si no está disparado.
    pub fn energized(&self, equipment: &ElementId) -> bool {
        self.circuit_of(equipment).is_none_or(|c| !c.tripped)
    }

    /// El siguiente tag libre con ese prefijo IEC 81346 (\`-Q\` → \`-Q3\`).
    pub fn next_tag(&self, prefix: &str) -> String {
        let used = self
            .supplies
            .iter()
            .map(|s| &s.tag)
            .chain(self.boards.iter().map(|b| &b.tag))
            .chain(self.circuits.iter().map(|c| &c.tag));
        let n = used
            .filter_map(|t| t.strip_prefix(prefix)?.parse::<u32>().ok())
            .max()
            .unwrap_or(0);
        format!("{prefix}{}", n + 1)
    }

    /// Qué está mal en un circuito por sí solo (al guardarlo).
    pub fn circuit_problem(c: &Circuit) -> Option<&'static str> {
        if !(c.tag.starts_with('-') && c.tag.len() > 1) {
            return Some("la designación va con guion, como -Q1 (IEC 81346)");
        }
        if !(c.voltage_v > 0.0 && c.voltage_v.is_finite()) {
            return Some("la tensión debe ser positiva");
        }
        if !matches!(c.phases, 1 | 3) {
            return Some("el circuito es monofásico o trifásico");
        }
        if !(c.protection.rating_a > 0.0 && c.protection.rating_a.is_finite()) {
            return Some("la corriente nominal de la protección debe ser positiva");
        }
        if !(c.cable.section_mm2 > 0.0 && c.cable.length_m >= 0.0) {
            return Some("el cable necesita sección positiva y largo no negativo");
        }
        None
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// 240 V monofásica, un tablero y un circuito con SSR para \`loads\`.
    pub(crate) fn sample(loads: &[&str], rating_a: f64) -> Electrical {
        Electrical {
            supplies: vec![Supply {
                id: ElementId::new("red"),
                tag: "-XD1".into(),
                voltage_v: 240.0,
                phases: 1,
                frequency_hz: 60.0,
                max_a: 50.0,
            }],
            boards: vec![Board {
                id: ElementId::new("tablero"),
                tag: "-A1".into(),
                name: "Tablero general".into(),
                supply_id: ElementId::new("red"),
            }],
            circuits: vec![Circuit {
                id: ElementId::new("c1"),
                tag: "-Q1".into(),
                board_id: ElementId::new("tablero"),
                voltage_v: 240.0,
                phases: 1,
                protection: Protection {
                    kind: ProtectionKind::Breaker,
                    rating_a,
                    rcd: true,
                },
                switching: Switching::Ssr,
                cable: Cable {
                    section_mm2: 2.5,
                    length_m: 10.0,
                },
                loads: loads.iter().map(|l| ElementId::new(*l)).collect(),
                tripped: false,
            }],
        }
    }

    #[test]
    fn tags_count_up_and_a_tripped_circuit_leaves_its_loads_without_power() {
        let mut e = sample(&["eh-1"], 20.0);
        assert_eq!(e.next_tag("-Q"), "-Q2");
        assert_eq!(e.next_tag("-K"), "-K1");
        assert!(e.energized(&ElementId::new("eh-1")));
        e.circuits[0].tripped = true;
        assert!(!e.energized(&ElementId::new("eh-1")));
        assert!(e.energized(&ElementId::new("sin-circuito")));
        assert!(Electrical::circuit_problem(&e.circuits[0]).is_none());
        e.circuits[0].tag = "Q1".into();
        assert!(Electrical::circuit_problem(&e.circuits[0]).is_some());
    }
}
