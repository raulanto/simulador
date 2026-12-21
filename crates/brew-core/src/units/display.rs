//! Unidades de visualización (ISO 80000, códigos UCUM). El dominio guarda siempre la unidad SI
//! de la variable; esto convierte al mostrar (`from_si`) y al capturar (`to_si`). Las que
//! dependen de algo más (el % del rango, el % de saturación de oxígeno) lo toman de
//! `UnitContext`.

use serde::{Deserialize, Serialize};

use super::Range;
use crate::sensor::SensorKind;

/// Presión atmosférica normal, en Pa: la diferencia entre absoluta y manométrica.
pub const ATMOSPHERE_PA: f64 = 101_325.0;
const PSI_PA: f64 = 6_894.757_293_168;
const US_GALLON_L: f64 = 3.785_411_784;
/// Densidad del agua a 20 °C, kg/m³: la referencia de la gravedad específica (SG 20/20).
pub const WATER_20C: f64 = 998.2;
/// Densidad del CO₂ en condiciones normales (0 °C, 1 atm), g/L: 1 vol de CO₂ por volumen de
/// cerveza.
const CO2_G_PER_VOL: f64 = 1.977;

/// Lo que algunas conversiones necesitan además del valor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitContext {
    /// Rango del sensor, para el % del rango.
    pub span: Range,
    /// Temperatura del líquido, para el % de saturación de oxígeno.
    pub temp_c: f64,
}

impl Default for UnitContext {
    fn default() -> Self {
        Self {
            span: Range {
                min: 0.0,
                max: 100.0,
            },
            temp_c: 20.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DisplayUnit {
    Celsius,
    Kelvin,
    Fahrenheit,
    /// Presión manométrica (relativa a la atmósfera), como la guarda el dominio.
    Pascal,
    Kilopascal,
    Bar,
    Psi,
    /// Presión absoluta: la manométrica más una atmósfera normal.
    KilopascalAbs,
    BarAbs,
    PsiAbs,
    Liter,
    CubicMeter,
    UsGallon,
    /// Porcentaje del rango del sensor.
    PercentOfRange,
    LiterPerSecond,
    LiterPerMinute,
    CubicMeterPerHour,
    UsGallonPerMinute,
    KilogramPerCubicMeter,
    GramPerCubicCentimeter,
    /// Gravedad específica 20/20.
    SpecificGravity,
    /// Grados Plato: % en masa de extracto (tabla ASBC, polinomio de tercer grado).
    Plato,
    MilligramPerLiter,
    /// % de saturación del oxígeno en agua dulce a 1 atm y la temperatura del líquido.
    PercentSaturation,
    Ph,
    MicrosiemensPerCentimeter,
    MillisiemensPerCentimeter,
    GramPerLiter,
    /// Volúmenes de CO₂ por volumen de líquido.
    Co2Volumes,
    Ntu,
}

impl DisplayUnit {
    /// Las que se ofrecen para una variable; la primera es su unidad SI.
    pub fn options(kind: SensorKind) -> &'static [DisplayUnit] {
        use DisplayUnit::*;
        match kind {
            SensorKind::Temperature => &[Celsius, Kelvin, Fahrenheit],
            SensorKind::Pressure => &[Pascal, Kilopascal, Bar, Psi, KilopascalAbs, BarAbs, PsiAbs],
            SensorKind::Level => &[Liter, CubicMeter, UsGallon, PercentOfRange],
            SensorKind::Flow => &[
                LiterPerSecond,
                LiterPerMinute,
                CubicMeterPerHour,
                UsGallonPerMinute,
            ],
            SensorKind::Density => &[
                KilogramPerCubicMeter,
                GramPerCubicCentimeter,
                SpecificGravity,
                Plato,
            ],
            SensorKind::DissolvedOxygen => &[MilligramPerLiter, PercentSaturation],
            SensorKind::Ph => &[Ph],
            SensorKind::Conductivity => &[MicrosiemensPerCentimeter, MillisiemensPerCentimeter],
            SensorKind::Co2 => &[GramPerLiter, Co2Volumes],
            SensorKind::Turbidity => &[Ntu],
        }
    }

    /// La unidad SI de la variable, la que guarda el dominio.
    pub fn si(kind: SensorKind) -> DisplayUnit {
        Self::options(kind)[0]
    }

    pub fn fits(self, kind: SensorKind) -> bool {
        Self::options(kind).contains(&self)
    }

    pub fn symbol(self) -> &'static str {
        use DisplayUnit::*;
        match self {
            Celsius => "°C",
            Kelvin => "K",
            Fahrenheit => "°F",
            Pascal => "Pa",
            Kilopascal => "kPa",
            Bar => "bar",
            Psi => "psi",
            KilopascalAbs => "kPa abs",
            BarAbs => "bar abs",
            PsiAbs => "psia",
            Liter => "L",
            CubicMeter => "m³",
            UsGallon => "gal",
            PercentOfRange => "%",
            LiterPerSecond => "L/s",
            LiterPerMinute => "L/min",
            CubicMeterPerHour => "m³/h",
            UsGallonPerMinute => "gpm",
            KilogramPerCubicMeter => "kg/m³",
            GramPerCubicCentimeter => "g/cm³",
            SpecificGravity => "SG",
            Plato => "°P",
            MilligramPerLiter => "mg/L",
            PercentSaturation => "% sat",
            Ph => "pH",
            MicrosiemensPerCentimeter => "µS/cm",
            MillisiemensPerCentimeter => "mS/cm",
            GramPerLiter => "g/L",
            Co2Volumes => "vol",
            Ntu => "NTU",
        }
    }

    /// Código UCUM; las que UCUM no tiene van como anotación entre llaves.
    pub fn ucum(self) -> &'static str {
        use DisplayUnit::*;
        match self {
            Celsius => "Cel",
            Kelvin => "K",
            Fahrenheit => "[degF]",
            Pascal => "Pa",
            Kilopascal => "kPa",
            Bar => "bar",
            Psi => "[psi]",
            KilopascalAbs => "kPa{abs}",
            BarAbs => "bar{abs}",
            PsiAbs => "[psi]{abs}",
            Liter => "L",
            CubicMeter => "m3",
            UsGallon => "[gal_us]",
            PercentOfRange => "%{range}",
            LiterPerSecond => "L/s",
            LiterPerMinute => "L/min",
            CubicMeterPerHour => "m3/h",
            UsGallonPerMinute => "[gal_us]/min",
            KilogramPerCubicMeter => "kg/m3",
            GramPerCubicCentimeter => "g/cm3",
            SpecificGravity => "{SG}",
            Plato => "{degP}",
            MilligramPerLiter => "mg/L",
            PercentSaturation => "%{sat}",
            Ph => "[pH]",
            MicrosiemensPerCentimeter => "uS/cm",
            MillisiemensPerCentimeter => "mS/cm",
            GramPerLiter => "g/L",
            Co2Volumes => "{vol}",
            Ntu => "{NTU}",
        }
    }

    /// Del valor SI de la variable a esta unidad.
    pub fn from_si(self, v: f64, ctx: UnitContext) -> f64 {
        use DisplayUnit::*;
        match self {
            Kelvin => v + 273.15,
            Fahrenheit => v * 9.0 / 5.0 + 32.0,
            Kilopascal => v / 1e3,
            Bar => v / 1e5,
            Psi => v / PSI_PA,
            KilopascalAbs => (v + ATMOSPHERE_PA) / 1e3,
            BarAbs => (v + ATMOSPHERE_PA) / 1e5,
            PsiAbs => (v + ATMOSPHERE_PA) / PSI_PA,
            CubicMeter => v / 1e3,
            UsGallon => v / US_GALLON_L,
            PercentOfRange => percent(v, ctx.span),
            LiterPerMinute => v * 60.0,
            CubicMeterPerHour => v * 3.6,
            UsGallonPerMinute => v * 60.0 / US_GALLON_L,
            GramPerCubicCentimeter => v / 1e3,
            SpecificGravity => v / WATER_20C,
            Plato => plato(v / WATER_20C),
            PercentSaturation => v / oxygen_saturation(ctx.temp_c) * 100.0,
            MillisiemensPerCentimeter => v / 1e3,
            Co2Volumes => v / CO2_G_PER_VOL,
            Celsius
            | Pascal
            | Liter
            | LiterPerSecond
            | KilogramPerCubicMeter
            | MilligramPerLiter
            | Ph
            | MicrosiemensPerCentimeter
            | GramPerLiter
            | Ntu => v,
        }
    }

    /// De esta unidad al valor SI de la variable.
    pub fn to_si(self, v: f64, ctx: UnitContext) -> f64 {
        use DisplayUnit::*;
        match self {
            Kelvin => v - 273.15,
            Fahrenheit => (v - 32.0) * 5.0 / 9.0,
            Kilopascal => v * 1e3,
            Bar => v * 1e5,
            Psi => v * PSI_PA,
            KilopascalAbs => v * 1e3 - ATMOSPHERE_PA,
            BarAbs => v * 1e5 - ATMOSPHERE_PA,
            PsiAbs => v * PSI_PA - ATMOSPHERE_PA,
            CubicMeter => v * 1e3,
            UsGallon => v * US_GALLON_L,
            PercentOfRange => ctx.span.min + v / 100.0 * (ctx.span.max - ctx.span.min),
            LiterPerMinute => v / 60.0,
            CubicMeterPerHour => v / 3.6,
            UsGallonPerMinute => v * US_GALLON_L / 60.0,
            GramPerCubicCentimeter => v * 1e3,
            SpecificGravity => v * WATER_20C,
            Plato => gravity_of_plato(v) * WATER_20C,
            PercentSaturation => v / 100.0 * oxygen_saturation(ctx.temp_c),
            MillisiemensPerCentimeter => v * 1e3,
            Co2Volumes => v * CO2_G_PER_VOL,
            Celsius
            | Pascal
            | Liter
            | LiterPerSecond
            | KilogramPerCubicMeter
            | MilligramPerLiter
            | Ph
            | MicrosiemensPerCentimeter
            | GramPerLiter
            | Ntu => v,
        }
    }
}

fn percent(v: f64, span: Range) -> f64 {
    let width = span.max - span.min;
    if width > 0.0 {
        (v - span.min) / width * 100.0
    } else {
        0.0
    }
}

/// °Plato a partir de la gravedad específica (ASBC).
pub fn plato(sg: f64) -> f64 {
    -616.868 + 1111.14 * sg - 630.272 * sg * sg + 135.997 * sg * sg * sg
}

/// La gravedad específica que da `p` °Plato: el polinomio crece en el rango útil, así que se
/// invierte por bisección para que la ida y vuelta sea exacta.
fn gravity_of_plato(p: f64) -> f64 {
    let (mut lo, mut hi) = (0.9, 1.3);
    for _ in 0..80 {
        let mid = (lo + hi) / 2.0;
        if plato(mid) < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

/// Oxígeno disuelto de saturación en agua dulce a 1 atm, mg/L, a `t` °C (0–40 °C): ecuación de
/// Benson y Krause (1984), la de las tablas de ISO 5814 y APHA 4500-O.
pub fn oxygen_saturation(t: f64) -> f64 {
    let k = t.clamp(0.0, 40.0) + 273.15;
    (-139.344_11 + 1.575_701e5 / k - 6.642_308e7 / k.powi(2) + 1.243_800e10 / k.powi(3)
        - 8.621_949e11 / k.powi(4))
    .exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_unit_round_trips_and_belongs_to_its_variable() {
        let ctx = UnitContext {
            span: Range {
                min: 0.0,
                max: 60.0,
            },
            temp_c: 12.0,
        };
        for kind in SensorKind::ALL {
            assert!(DisplayUnit::si(kind).fits(kind));
            for u in DisplayUnit::options(kind) {
                let samples: &[f64] = if kind == SensorKind::Density {
                    &[990.0, 1048.0, 1100.0]
                } else {
                    &[0.0, 1.5, 1048.0, 101_325.0]
                };
                for &v in samples {
                    let back = u.to_si(u.from_si(v, ctx), ctx);
                    assert!(
                        (back - v).abs() < 1e-6 * v.abs().max(1.0),
                        "{u:?} {v} → {back}"
                    );
                }
            }
        }
    }

    #[test]
    fn known_values() {
        let c = UnitContext::default();
        assert!((DisplayUnit::Fahrenheit.from_si(100.0, c) - 212.0).abs() < 1e-9);
        assert!((DisplayUnit::Kelvin.from_si(0.0, c) - 273.15).abs() < 1e-9);
        assert!((DisplayUnit::Psi.from_si(100_000.0, c) - 14.5038).abs() < 1e-3);
        assert!((DisplayUnit::BarAbs.from_si(0.0, c) - 1.01325).abs() < 1e-9);
        assert!((DisplayUnit::UsGallonPerMinute.from_si(1.0, c) - 15.85).abs() < 0.01);
        assert!((DisplayUnit::CubicMeterPerHour.from_si(1.0, c) - 3.6).abs() < 1e-9);
        // SG 1,048 son unos 12 °P.
        let p = DisplayUnit::Plato.from_si(1.048 * WATER_20C, c);
        assert!((p - 11.9).abs() < 0.1, "{p}");
        // A 20 °C el agua saturada tiene unos 9,1 mg/L.
        assert!((oxygen_saturation(20.0) - 9.09).abs() < 0.05);
        let range = UnitContext {
            span: Range {
                min: 0.0,
                max: 60.0,
            },
            temp_c: 20.0,
        };
        assert!((DisplayUnit::PercentOfRange.from_si(15.0, range) - 25.0).abs() < 1e-9);
    }
}
