//! Tipo de instrumento: lo que mide (variable ISA-5.1 y magnitud ISO 80000), cómo lo mide y qué
//! entrega. Los atributos siguen la estructura de datos de IEC 61987: principio, norma de
//! producto, rango LRV–URV, exactitud, resolución, tiempo de respuesta, señal, grado IP,
//! partes mojadas y conexión a proceso.

use serde::{Deserialize, Serialize};

use super::design::ip_ok;
use super::isa;
use crate::id::ElementId;
use crate::sensor::SensorKind;
use crate::units::Range;

/// Exactitud: valor absoluto en la unidad de la variable, o porcentaje del span (URV − LRV).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Accuracy {
    Absolute(f64),
    PercentOfSpan(f64),
}

impl Accuracy {
    /// La exactitud en la unidad de la variable, para un rango dado.
    pub fn absolute(self, range: Range) -> f64 {
        match self {
            Self::Absolute(a) => a,
            Self::PercentOfSpan(p) => p / 100.0 * (range.max - range.min),
        }
    }

    fn value(self) -> f64 {
        match self {
            Self::Absolute(a) | Self::PercentOfSpan(a) => a,
        }
    }
}

/// Señal de salida del instrumento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Signal {
    /// 4–20 mA (IEC 60381-1), con niveles de falla de NAMUR NE 43.
    Current4To20,
    /// 4–20 mA con HART superpuesto.
    Current4To20Hart,
    /// 0–10 V (IEC 60381-2).
    Voltage0To10,
    ModbusRtu,
    /// IO-Link (IEC 61131-9).
    IoLink,
    /// Tren de pulsos proporcional (caudalímetros).
    Pulse,
    /// Contacto seco (interruptores).
    Contact,
    /// Inalámbrico con batería (WirelessHART, IEC 62591).
    Wireless,
    /// Sin señal: solo indicación local.
    Local,
}

impl Signal {
    pub const ALL: [Self; 9] = [
        Self::Current4To20,
        Self::Current4To20Hart,
        Self::Voltage0To10,
        Self::ModbusRtu,
        Self::IoLink,
        Self::Pulse,
        Self::Contact,
        Self::Wireless,
        Self::Local,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Current4To20 => "4–20 mA (IEC 60381-1, NAMUR NE 43)",
            Self::Current4To20Hart => "4–20 mA + HART",
            Self::Voltage0To10 => "0–10 V (IEC 60381-2)",
            Self::ModbusRtu => "Modbus RTU (RS-485)",
            Self::IoLink => "IO-Link (IEC 61131-9)",
            Self::Pulse => "Pulsos",
            Self::Contact => "Contacto seco",
            Self::Wireless => "Inalámbrico con batería (WirelessHART, IEC 62591)",
            Self::Local => "Indicación local, sin señal",
        }
    }
}

/// Clase de tolerancia de una termorresistencia de platino según IEC 60751.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RtdClass {
    AA,
    A,
    B,
    C,
}

impl RtdClass {
    pub const ALL: [Self; 4] = [Self::AA, Self::A, Self::B, Self::C];

    /// Tolerancia ±(a + b·|t|) en °C a la temperatura `t_c`.
    pub fn tolerance(self, t_c: f64) -> f64 {
        let (a, b) = match self {
            Self::AA => (0.1, 0.0017),
            Self::A => (0.15, 0.002),
            Self::B => (0.3, 0.005),
            Self::C => (0.6, 0.01),
        };
        a + b * t_c.abs()
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AA => "Clase AA: ±(0,1 + 0,0017·|t|) °C",
            Self::A => "Clase A: ±(0,15 + 0,002·|t|) °C",
            Self::B => "Clase B: ±(0,3 + 0,005·|t|) °C",
            Self::C => "Clase C: ±(0,6 + 0,01·|t|) °C",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstrumentType {
    pub id: ElementId,
    pub name: String,
    /// Variable medida: primera letra ISA-5.1, unidad y modelo del motor.
    pub variable: SensorKind,
    /// Letras de función ISA-5.1 después de la variable: `T` transmisor, `I` indicador…
    pub function: String,
    /// Principio de medición, por ejemplo «RTD Pt100, 3 hilos».
    pub principle: String,
    /// Norma de producto que cumple, por ejemplo «IEC 60751».
    #[serde(default)]
    pub standard: String,
    /// Rango de medición LRV–URV, en la unidad SI de la variable.
    pub range: Range,
    pub accuracy: Accuracy,
    pub resolution: f64,
    /// Tiempo de respuesta T90, en s.
    pub response_s: f64,
    pub signal: Signal,
    /// Grado de protección según IEC 60529.
    #[serde(default)]
    pub ip: String,
    /// Material de las partes mojadas.
    #[serde(default)]
    pub wetted: String,
    /// Conexión a proceso, por ejemplo «Tri-Clamp 1,5" (DIN 32676)».
    #[serde(default)]
    pub connection: String,
    /// Solo para RTD: clase de tolerancia según IEC 60751.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rtd_class: Option<RtdClass>,
}

impl InstrumentType {
    /// Las letras del tag: variable más función, por ejemplo `TT`.
    pub fn letters(&self) -> String {
        format!("{}{}", self.variable.letter(), self.function)
    }

    /// Exactitud en la unidad de la variable, en el peor punto del rango.
    pub fn accuracy_abs(&self) -> f64 {
        let base = self.accuracy.absolute(self.range);
        match self.rtd_class {
            Some(c) => base.max(c.tolerance(self.range.min).max(c.tolerance(self.range.max))),
            None => base,
        }
    }

    /// Lo que falla del tipo para guardarlo, si algo.
    pub fn problem(&self) -> Option<String> {
        self.problems().into_iter().next().map(|(_, p)| p)
    }

    /// Cada problema con su campo (`name`, `function`, `range`, `accuracy`, `resolution`,
    /// `response_s`, `rtd_class`, `ip`), para mostrarlo junto a él.
    pub fn problems(&self) -> Vec<(&'static str, String)> {
        let (lo, hi) = (self.range.min, self.range.max);
        let a = self.accuracy.value();
        let checks = [
            (
                self.id.0.trim().is_empty() || self.name.trim().is_empty(),
                "name",
                "el instrumento necesita id y nombre",
            ),
            (
                !(lo.is_finite() && hi.is_finite() && lo < hi),
                "range",
                "el rango necesita LRV menor que URV",
            ),
            (
                !(a.is_finite() && a > 0.0),
                "accuracy",
                "la exactitud debe ser mayor que 0",
            ),
            (
                !(self.resolution.is_finite() && self.resolution > 0.0),
                "resolution",
                "la resolución debe ser mayor que 0",
            ),
            (
                !(self.response_s.is_finite() && self.response_s >= 0.0),
                "response_s",
                "el tiempo de respuesta va de 0 s en adelante",
            ),
            (
                self.rtd_class.is_some() && self.variable != SensorKind::Temperature,
                "rtd_class",
                "la clase IEC 60751 solo aplica a temperatura",
            ),
        ];
        let mut out: Vec<(&'static str, String)> = checks
            .into_iter()
            .filter(|(bad, _, _)| *bad)
            .map(|(_, f, t)| (f, t.to_string()))
            .collect();
        if let Some(p) = isa::function_problem(&self.function) {
            out.push(("function", p));
        }
        if !ip_ok(&self.ip) {
            out.push((
                "ip",
                format!(
                    "«{}» no es un grado IP (IEC 60529), por ejemplo IP67",
                    self.ip
                ),
            ));
        }
        out
    }

    /// Desviación del ruido simulado que corresponde a la exactitud: un tercio, para que el
    /// 99,7 % de las lecturas quede dentro de la exactitud declarada.
    pub fn noise(&self) -> f64 {
        self.accuracy_abs() / 3.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn problems_name_their_field() {
        let mut t = super::super::base_instruments().remove(0);
        t.range = Range {
            min: 10.0,
            max: 5.0,
        };
        t.ip = "IP6".into();
        t.function = "Q".into();
        let fields: Vec<_> = t.problems().into_iter().map(|(f, _)| f).collect();
        assert_eq!(fields, ["range", "function", "ip"]);
        assert!(t.problem().is_some_and(|p| p.contains("LRV")));
    }

    #[test]
    fn iec_60751_tolerances() {
        assert!((RtdClass::A.tolerance(0.0) - 0.15).abs() < 1e-12);
        assert!((RtdClass::A.tolerance(100.0) - 0.35).abs() < 1e-12);
        assert!((RtdClass::B.tolerance(-100.0) - 0.8).abs() < 1e-12);
        assert!((RtdClass::AA.tolerance(100.0) - 0.27).abs() < 1e-12);
        assert!((RtdClass::C.tolerance(200.0) - 2.6).abs() < 1e-12);
    }

    #[test]
    fn accuracy_of_span_and_rtd_worst_point() {
        let r = Range {
            min: 0.0,
            max: 400_000.0,
        };
        assert!((Accuracy::PercentOfSpan(0.25).absolute(r) - 1000.0).abs() < 1e-9);
        let pt100 = super::super::base_instruments()
            .into_iter()
            .find(|i| i.rtd_class.is_some())
            .unwrap_or_else(|| panic!("falta la Pt100"));
        // Clase A de -50 a 250 °C: el peor punto es 250 °C, 0,15 + 0,5.
        assert!((pt100.accuracy_abs() - 0.65).abs() < 1e-9);
    }
}
