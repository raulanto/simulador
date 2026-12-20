//! Catálogo base de instrumentos: equipos reales típicos de una planta pequeña, con su norma de
//! producto. Las de análisis están en `base_analysis.rs`. Ver ADR 0002.

use super::instrument::{Accuracy, InstrumentType, RtdClass, Signal};
use crate::id::ElementId;
use crate::sensor::SensorKind;
use crate::units::Range;

const CLAMP: &str = "Tri-Clamp 1,5\" (DIN 32676)";
const SS316: &str = "Acero inoxidable 1.4404 (AISI 316L)";

pub(super) struct Spec {
    pub(super) id: &'static str,
    pub(super) name: &'static str,
    pub(super) variable: SensorKind,
    pub(super) function: &'static str,
    pub(super) principle: &'static str,
    pub(super) standard: &'static str,
    pub(super) range: (f64, f64),
    pub(super) accuracy: Accuracy,
    pub(super) resolution: f64,
    pub(super) response_s: f64,
    pub(super) signal: Signal,
    pub(super) ip: &'static str,
    pub(super) connection: &'static str,
    pub(super) rtd_class: Option<RtdClass>,
}

fn specs() -> [Spec; 11] {
    use Accuracy::*;
    use SensorKind::*;
    use Signal::*;
    [
        Spec {
            id: "inst-pt100",
            name: "Pt100 clase A, 3 hilos, en termopozo",
            variable: Temperature,
            function: "T",
            principle: "Termorresistencia de platino Pt100 (R0 = 100 Ω, α = 0,00385/°C), 3 hilos, con transmisor en cabezal",
            standard: "IEC 60751",
            range: (-50.0, 250.0),
            accuracy: Absolute(0.15),
            resolution: 0.1,
            response_s: 8.0,
            signal: Current4To20,
            ip: "IP67",
            connection: "Termopozo con Tri-Clamp 1,5\" (DIN 32676)",
            rtd_class: Some(RtdClass::A),
        },
        Spec {
            id: "inst-tc-k",
            name: "Termopar tipo K, clase 1",
            variable: Temperature,
            function: "T",
            principle: "Termopar tipo K (NiCr–NiAl), unión aislada, con transmisor en cabezal",
            standard: "IEC 60584-1",
            range: (-40.0, 375.0),
            accuracy: Absolute(1.5),
            resolution: 0.1,
            response_s: 3.0,
            signal: Current4To20,
            ip: "IP65",
            connection: "Rosca 1/2\" NPT",
            rtd_class: None,
        },
        Spec {
            id: "inst-bimetalico",
            name: "Termómetro bimetálico de carátula",
            variable: Temperature,
            function: "I",
            principle: "Espiral bimetálica, carátula de 100 mm",
            standard: "EN 13190",
            range: (0.0, 120.0),
            accuracy: PercentOfSpan(1.0),
            resolution: 1.0,
            response_s: 40.0,
            signal: Local,
            ip: "IP65",
            connection: CLAMP,
            rtd_class: None,
        },
        Spec {
            id: "inst-nivel-hidrostatico",
            name: "Transmisor de nivel hidrostático",
            variable: Level,
            function: "T",
            principle: "Presión hidrostática en el fondo, celda piezorresistiva; el volumen sale de la geometría del recipiente",
            standard: "IEC 60770-1",
            range: (0.0, 60.0),
            accuracy: PercentOfSpan(0.25),
            resolution: 0.1,
            response_s: 1.0,
            signal: Current4To20,
            ip: "IP68",
            connection: CLAMP,
            rtd_class: None,
        },
        Spec {
            id: "inst-nivel-radar",
            name: "Transmisor de nivel radar 80 GHz",
            variable: Level,
            function: "T",
            principle: "Radar FMCW de 80 GHz sin contacto; el volumen sale de la geometría del recipiente",
            standard: "ETSI EN 302 729",
            range: (0.0, 60.0),
            accuracy: PercentOfSpan(0.1),
            resolution: 0.05,
            response_s: 2.0,
            signal: Current4To20Hart,
            ip: "IP68",
            connection: "Tri-Clamp 2\" (DIN 32676)",
            rtd_class: None,
        },
        Spec {
            id: "inst-presion",
            name: "Transmisor de presión manométrica 0–4 bar",
            variable: Pressure,
            function: "T",
            principle: "Celda piezorresistiva con membrana aflorante; también para presión de CO₂ en tanques",
            standard: "IEC 60770-1",
            range: (0.0, 400_000.0),
            accuracy: PercentOfSpan(0.25),
            resolution: 100.0,
            response_s: 0.1,
            signal: Current4To20,
            ip: "IP67",
            connection: CLAMP,
            rtd_class: None,
        },
        Spec {
            id: "inst-bourdon",
            name: "Manómetro de Bourdon, clase 1,6",
            variable: Pressure,
            function: "I",
            principle: "Tubo de Bourdon, carátula de 63 mm con glicerina",
            standard: "EN 837-1",
            range: (0.0, 400_000.0),
            accuracy: PercentOfSpan(1.6),
            resolution: 5_000.0,
            response_s: 1.0,
            signal: Local,
            ip: "IP65",
            connection: "Rosca 1/4\" NPT",
            rtd_class: None,
        },
        Spec {
            id: "inst-flujo-magnetico",
            name: "Caudalímetro electromagnético",
            variable: Flow,
            function: "T",
            principle: "Inducción electromagnética (ley de Faraday); requiere líquido conductor ≥ 5 µS/cm",
            standard: "ISO 20456",
            range: (0.0, 2.0),
            accuracy: PercentOfSpan(0.5),
            resolution: 0.001,
            response_s: 1.0,
            signal: Current4To20,
            ip: "IP67",
            connection: "Tri-Clamp 1\" (DIN 32676)",
            rtd_class: None,
        },
        Spec {
            id: "inst-flujo-turbina",
            name: "Caudalímetro de turbina con sensor Hall",
            variable: Flow,
            function: "T",
            principle: "Rotor de turbina con imán y sensor de efecto Hall; frecuencia proporcional al caudal",
            standard: "Sin norma de producto (dato del fabricante)",
            range: (0.0, 0.5),
            accuracy: PercentOfSpan(3.0),
            resolution: 0.001,
            response_s: 0.5,
            signal: Pulse,
            ip: "IP65",
            connection: "Rosca 1/2\" BSP",
            rtd_class: None,
        },
        Spec {
            id: "inst-densidad-horquilla",
            name: "Densímetro de horquilla vibrante",
            variable: Density,
            function: "T",
            principle: "Frecuencia de resonancia de una horquilla sumergida, compensada en temperatura",
            standard: "ISO 15212-2",
            range: (990.0, 1100.0),
            accuracy: Absolute(0.1),
            resolution: 0.1,
            response_s: 5.0,
            signal: Current4To20Hart,
            ip: "IP67",
            connection: CLAMP,
            rtd_class: None,
        },
        Spec {
            id: "inst-densidad-coriolis",
            name: "Densímetro y caudalímetro Coriolis",
            variable: Density,
            function: "T",
            principle: "Efecto Coriolis en tubos vibrantes; mide densidad y caudal másico",
            standard: "ISO 10790",
            range: (900.0, 1200.0),
            accuracy: Absolute(0.5),
            resolution: 0.1,
            response_s: 1.0,
            signal: ModbusRtu,
            ip: "IP67",
            connection: "Tri-Clamp 1\" (DIN 32676)",
            rtd_class: None,
        },
    ]
}

/// Los instrumentos base, como datos.
pub fn base_instruments() -> Vec<InstrumentType> {
    specs()
        .into_iter()
        .chain(super::base_analysis::specs())
        .map(|s| InstrumentType {
            id: ElementId::new(s.id),
            name: s.name.into(),
            variable: s.variable,
            function: s.function.into(),
            principle: s.principle.into(),
            standard: s.standard.into(),
            range: Range {
                min: s.range.0,
                max: s.range.1,
            },
            accuracy: s.accuracy,
            resolution: s.resolution,
            response_s: s.response_s,
            signal: s.signal,
            ip: s.ip.into(),
            wetted: if s.signal == Signal::Local && s.variable == SensorKind::Pressure {
                "Aleación de cobre (CuSn)".into()
            } else {
                SS316.into()
            },
            connection: s.connection.into(),
            rtd_class: s.rtd_class,
        })
        .collect()
}

/// El instrumento base que se asigna a los sensores sin tipo (archivos anteriores al esquema 9).
pub fn default_instrument(variable: SensorKind) -> ElementId {
    ElementId::new(match variable {
        SensorKind::Temperature => "inst-pt100",
        SensorKind::Level => "inst-nivel-hidrostatico",
        SensorKind::Pressure => "inst-presion",
        SensorKind::Flow => "inst-flujo-magnetico",
        SensorKind::Density => "inst-densidad-horquilla",
        SensorKind::Ph => "inst-ph",
        SensorKind::DissolvedOxygen => "inst-od-optico",
        SensorKind::Conductivity => "inst-conductividad",
        SensorKind::Co2 => "inst-co2",
        SensorKind::Turbidity => "inst-turbidez",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_instruments_are_valid_and_cover_every_variable() {
        let all = base_instruments();
        for i in &all {
            assert_eq!(i.problem(), None, "{}", i.name);
        }
        for v in SensorKind::ALL {
            let d = default_instrument(v);
            let i = all.iter().find(|i| i.id == d);
            assert_eq!(i.map(|i| i.variable), Some(v));
            assert_eq!(i.map(|i| i.letters()), Some(format!("{}T", v.letter())));
        }
    }
}
