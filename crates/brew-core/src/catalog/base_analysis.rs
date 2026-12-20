//! Instrumentos base de análisis (ISA-5.1 `A`): pH, oxígeno disuelto, conductividad, CO₂
//! disuelto y turbidez, con la norma de producto o de método que siguen.

use super::base_instruments::Spec;
use super::instrument::{Accuracy, Signal};
use crate::sensor::SensorKind;

const PROBE: &str = "Portasondas de 25 mm (Ingold) con Tri-Clamp 2\" (DIN 32676)";

pub(super) fn specs() -> [Spec; 5] {
    use Accuracy::*;
    use SensorKind::*;
    use Signal::*;
    [
        Spec {
            id: "inst-ph",
            name: "Electrodo de pH de vidrio, referencia Ag/AgCl, con Pt1000",
            variable: Ph,
            function: "T",
            principle: "Membrana de vidrio sensible a H⁺ y referencia Ag/AgCl con electrolito gel; compensación de temperatura por Pt1000",
            standard: "IEC 60746-2",
            range: (0.0, 14.0),
            accuracy: Absolute(0.05),
            resolution: 0.01,
            response_s: 30.0,
            signal: Current4To20Hart,
            ip: "IP68",
            connection: PROBE,
            rtd_class: None,
        },
        Spec {
            id: "inst-od-optico",
            name: "Oxígeno disuelto óptico (luminiscencia)",
            variable: DissolvedOxygen,
            function: "T",
            principle: "Extinción de luminiscencia de un colorante por O₂; sin membrana ni electrolito (los galvánicos siguen ISO 5814)",
            standard: "ISO 17289",
            range: (0.0, 20.0),
            accuracy: Absolute(0.1),
            resolution: 0.01,
            response_s: 40.0,
            signal: Current4To20,
            ip: "IP68",
            connection: PROBE,
            rtd_class: None,
        },
        Spec {
            id: "inst-conductividad",
            name: "Conductividad inductiva (toroidal), referida a 25 °C",
            variable: Conductivity,
            function: "T",
            principle: "Dos bobinas toroidales inducen corriente en el líquido; compensación lineal a 25 °C",
            standard: "IEC 60746-3",
            range: (0.0, 20_000.0),
            accuracy: PercentOfSpan(0.5),
            resolution: 1.0,
            response_s: 10.0,
            signal: Current4To20,
            ip: "IP67",
            connection: PROBE,
            rtd_class: None,
        },
        Spec {
            id: "inst-co2",
            name: "CO₂ disuelto por expansión de volumen (ley de Henry)",
            variable: Co2,
            function: "T",
            principle: "Celda que expande la muestra y mide presión y temperatura de equilibrio; el CO₂ sale de la ley de Henry",
            standard: "ASBC Beer-13",
            range: (0.0, 10.0),
            accuracy: Absolute(0.05),
            resolution: 0.01,
            response_s: 60.0,
            signal: ModbusRtu,
            ip: "IP65",
            connection: "Tri-Clamp 1,5\" (DIN 32676)",
            rtd_class: None,
        },
        Spec {
            id: "inst-turbidez",
            name: "Turbidímetro nefelométrico 90°, 860 nm",
            variable: Turbidity,
            function: "T",
            principle: "Luz infrarroja de 860 nm y detector a 90°, insensible al color de la cerveza",
            standard: "ISO 7027-1",
            range: (0.0, 100.0),
            accuracy: PercentOfSpan(2.0),
            resolution: 0.1,
            response_s: 5.0,
            signal: Current4To20,
            ip: "IP67",
            connection: "Mirilla en línea con Tri-Clamp 1,5\" (DIN 32676)",
            rtd_class: None,
        },
    ]
}
