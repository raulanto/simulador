//! Datos de diseño de un tipo de equipo. Qué campos aplican depende de su clase (ISO 14224):
//! recipientes, válvulas, rotativos, eléctricos. Todos en unidades del SI; vacío = sin dato.

use serde::{Deserialize, Serialize};

use crate::equipment::{EquipmentClass, EquipmentKind};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Design {
    // Recipientes.
    /// Volumen nominal, en L.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nominal_l: Option<f64>,
    /// Presión de diseño manométrica, en Pa.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design_pressure_pa: Option<f64>,
    /// Temperatura de diseño, en °C.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design_temp_c: Option<f64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub jacketed: bool,
    /// Material de construcción o de las partes mojadas (EN 10088: 1.4301 = AISI 304).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub material: String,
    // Válvulas.
    /// Bola, mariposa, solenoide, retención…
    #[serde(skip_serializing_if = "String::is_empty")]
    pub valve_type: String,
    /// Manual, neumático, eléctrico.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub actuator: String,
    /// Posición sin energía: `Some(true)` normalmente abierta (NA), `Some(false)` cerrada (NC).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normally_open: Option<bool>,
    /// Diámetro nominal DN (ISO 6708).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dn: Option<u32>,
    /// Coeficiente de caudal Kv, en m³/h con 1 bar de caída (IEC 60534).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kv: Option<f64>,
    // Rotativos.
    /// Caudal nominal, en L/s.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rated_flow_lps: Option<f64>,
    /// Altura nominal, en m.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rated_head_m: Option<f64>,
    /// NPSH requerido en el punto de diseño, en m (ISO 9906); sin él, el motor usa 2 m.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub npsh_required_m: Option<f64>,
    // Eléctricos.
    /// Tensión nominal, en V.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voltage_v: Option<f64>,
    /// 1 o 3.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phases: Option<u8>,
    /// Grado de protección según IEC 60529, por ejemplo `IP55`.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub ip: String,
}

/// `IP` y dos cifras (IEC 60529); la segunda puede ser `X`.
pub(crate) fn ip_ok(ip: &str) -> bool {
    let b = ip.as_bytes();
    ip.is_empty()
        || (b.len() == 4
            && &ip[..2] == "IP"
            && (b[2].is_ascii_digit() || b[2] == b'X')
            && (b[3].is_ascii_digit() || b[3] == b'X'))
}

impl Design {
    /// Lo que no tiene sentido físico, si algo.
    pub fn problem(&self) -> Option<String> {
        self.problems().into_iter().next().map(|(_, p)| p)
    }

    /// Cada problema con el campo de `Design` que lo causa, para mostrarlo junto a él.
    pub fn problems(&self) -> Vec<(&'static str, String)> {
        let positive = [
            ("nominal_l", "el volumen nominal", self.nominal_l),
            ("kv", "el Kv", self.kv),
            ("rated_flow_lps", "el caudal nominal", self.rated_flow_lps),
            ("rated_head_m", "la altura nominal", self.rated_head_m),
            ("npsh_required_m", "el NPSH requerido", self.npsh_required_m),
            ("voltage_v", "la tensión", self.voltage_v),
        ];
        let mut out: Vec<(&'static str, String)> = positive
            .iter()
            .filter(|(_, _, v)| v.is_some_and(|v| !v.is_finite() || v <= 0.0))
            .map(|(f, what, _)| (*f, format!("{what} debe ser mayor que 0")))
            .collect();
        let pressure_bad = self
            .design_pressure_pa
            .is_some_and(|p| !p.is_finite() || p < 0.0);
        let checks = [
            (
                pressure_bad,
                "design_pressure_pa",
                "la presión de diseño va de 0 Pa en adelante",
            ),
            (
                self.design_temp_c.is_some_and(|t| !t.is_finite()),
                "design_temp_c",
                "la temperatura de diseño no es un número",
            ),
            (self.dn == Some(0), "dn", "el DN debe ser mayor que 0"),
            (
                self.phases.is_some_and(|f| f != 1 && f != 3),
                "phases",
                "las fases son 1 o 3",
            ),
        ];
        out.extend(
            checks
                .into_iter()
                .filter(|(bad, _, _)| *bad)
                .map(|(_, f, t)| (f, t.to_string())),
        );
        if !ip_ok(&self.ip) {
            out.push((
                "ip",
                format!(
                    "«{}» no es un grado IP (IEC 60529), por ejemplo IP65",
                    self.ip
                ),
            ));
        }
        out
    }

    /// Valores típicos de la plantilla cervecera, por modelo. Documentados en la ADR 0002.
    pub fn typical(kind: EquipmentKind) -> Self {
        let steel = "Acero inoxidable 1.4301 (AISI 304)".to_string();
        let d = Self::default();
        match kind {
            EquipmentKind::Tank => Self {
                nominal_l: Some(70.0),
                design_pressure_pa: Some(0.0),
                design_temp_c: Some(110.0),
                material: steel,
                ..d
            },
            EquipmentKind::Fermenter => Self {
                nominal_l: Some(60.0),
                design_pressure_pa: Some(100_000.0),
                design_temp_c: Some(40.0),
                jacketed: true,
                material: steel,
                ..d
            },
            EquipmentKind::BrightTank => Self {
                nominal_l: Some(60.0),
                design_pressure_pa: Some(300_000.0),
                design_temp_c: Some(40.0),
                material: steel,
                ..d
            },
            EquipmentKind::Valve => Self {
                valve_type: "Bola".into(),
                actuator: "Eléctrico".into(),
                normally_open: Some(false),
                dn: Some(15),
                kv: Some(12.0),
                material: steel,
                ..d
            },
            EquipmentKind::Pump => Self {
                rated_flow_lps: Some(0.3),
                rated_head_m: Some(4.0),
                voltage_v: Some(127.0),
                phases: Some(1),
                ip: "IP55".into(),
                material: steel,
                ..d
            },
            EquipmentKind::ExhaustFan => Self {
                voltage_v: Some(127.0),
                phases: Some(1),
                ip: "IP44".into(),
                ..d
            },
            EquipmentKind::Heater => Self {
                voltage_v: Some(220.0),
                phases: Some(1),
                ip: "IP65".into(),
                material: "Incoloy 800".into(),
                ..d
            },
            EquipmentKind::Chiller => Self {
                voltage_v: Some(127.0),
                phases: Some(1),
                ip: "IP24".into(),
                ..d
            },
            EquipmentKind::HeatExchanger => Self {
                design_pressure_pa: Some(1_000_000.0),
                material: "Acero inoxidable 1.4404 (AISI 316L)".into(),
                ..d
            },
            EquipmentKind::Generic => d,
            EquipmentKind::Sparger => Self {
                material: "Acero inoxidable 1.4404 (AISI 316L), sinterizado 2 µm".into(),
                ..d
            },
        }
    }

    /// Lo que se muestra de una clase. `None` en los campos que no aplican.
    pub fn applies(class: EquipmentClass, field: &str) -> bool {
        use EquipmentClass::*;
        match field {
            "nominal_l" | "jacketed" | "design_temp_c" => class == Vessel,
            "design_pressure_pa" => matches!(class, Vessel | HeatExchanger),
            "valve_type" | "actuator" | "normally_open" | "dn" | "kv" => class == Valve,
            "rated_flow_lps" | "rated_head_m" | "npsh_required_m" => class == Pump,
            "voltage_v" | "phases" | "ip" => class.is_electrical(),
            "material" => !matches!(class, Fan | Refrigeration),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typical_designs_are_valid_and_bad_values_are_named() {
        for k in EquipmentKind::ALL {
            assert_eq!(Design::typical(k).problem(), None, "{k:?}");
        }
        let bad = |d: Design| d.problem().unwrap_or_default();
        assert!(
            bad(Design {
                phases: Some(2),
                ..Default::default()
            })
            .contains("fases")
        );
        assert!(
            bad(Design {
                ip: "IP6".into(),
                ..Default::default()
            })
            .contains("IEC 60529")
        );
        assert!(
            bad(Design {
                kv: Some(0.0),
                ..Default::default()
            })
            .contains("Kv")
        );
        assert!(ip_ok("IPX4") && ip_ok("IP67") && !ip_ok("ip67"));
        assert!(Design::applies(EquipmentClass::Valve, "dn"));
        assert!(!Design::applies(EquipmentClass::Vessel, "dn"));
        assert!(Design::applies(EquipmentClass::Pump, "ip"));
    }
}
