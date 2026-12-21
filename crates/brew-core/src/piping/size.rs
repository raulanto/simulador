//! Dimensiones de tubo por norma: diámetro exterior y espesor de cada DN (ISO 6708). El
//! diámetro interior sale de ahí.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DimStandard {
    /// Tubo sanitario DIN 11850 serie 2.
    #[default]
    Din11850S2,
    /// Tubo sanitario ASME BPE (OD en pulgadas; DN equivalente aproximado).
    AsmeBpe,
    /// Tubo de acero inoxidable ISO 1127, serie D.
    Iso1127,
    /// Cédula 10S de ASME B36.19M.
    AsmeB3619Sch10S,
    /// PVC-U EN 1452, PN 10.
    Pvc1452,
}

/// (DN, diámetro exterior mm, espesor mm).
type Row = (u16, f64, f64);

const DIN_11850_S2: [Row; 10] = [
    (10, 13.0, 1.5),
    (15, 19.0, 1.5),
    (20, 23.0, 1.5),
    (25, 29.0, 1.5),
    (32, 35.0, 1.5),
    (40, 41.0, 1.5),
    (50, 53.0, 1.5),
    (65, 70.0, 2.0),
    (80, 85.0, 2.0),
    (100, 104.0, 2.0),
];
const ASME_BPE: [Row; 8] = [
    (10, 12.7, 1.65),
    (15, 19.05, 1.65),
    (25, 25.4, 1.65),
    (40, 38.1, 1.65),
    (50, 50.8, 1.65),
    (65, 63.5, 1.65),
    (80, 76.2, 1.65),
    (100, 101.6, 2.11),
];
const ISO_1127: [Row; 10] = [
    (10, 17.2, 1.6),
    (15, 21.3, 1.6),
    (20, 26.9, 1.6),
    (25, 33.7, 2.0),
    (32, 42.4, 2.0),
    (40, 48.3, 2.0),
    (50, 60.3, 2.0),
    (65, 76.1, 2.0),
    (80, 88.9, 2.3),
    (100, 114.3, 2.3),
];
const B36_19_10S: [Row; 9] = [
    (15, 21.3, 2.11),
    (20, 26.7, 2.11),
    (25, 33.4, 2.77),
    (32, 42.2, 2.77),
    (40, 48.3, 2.77),
    (50, 60.3, 2.77),
    (65, 73.0, 3.05),
    (80, 88.9, 3.05),
    (100, 114.3, 3.05),
];
const PVC_1452: [Row; 9] = [
    (15, 20.0, 1.5),
    (20, 25.0, 1.5),
    (25, 32.0, 1.8),
    (32, 40.0, 1.9),
    (40, 50.0, 2.4),
    (50, 63.0, 3.0),
    (65, 75.0, 3.6),
    (80, 90.0, 4.3),
    (100, 110.0, 5.3),
];

impl DimStandard {
    pub const ALL: [Self; 5] = [
        Self::Din11850S2,
        Self::AsmeBpe,
        Self::Iso1127,
        Self::AsmeB3619Sch10S,
        Self::Pvc1452,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Din11850S2 => "DIN 11850 serie 2 (sanitario)",
            Self::AsmeBpe => "ASME BPE (sanitario, OD en pulgadas)",
            Self::Iso1127 => "ISO 1127 serie D",
            Self::AsmeB3619Sch10S => "ASME B36.19M cédula 10S",
            Self::Pvc1452 => "EN 1452 PVC-U PN 10",
        }
    }

    fn rows(self) -> &'static [Row] {
        match self {
            Self::Din11850S2 => &DIN_11850_S2,
            Self::AsmeBpe => &ASME_BPE,
            Self::Iso1127 => &ISO_1127,
            Self::AsmeB3619Sch10S => &B36_19_10S,
            Self::Pvc1452 => &PVC_1452,
        }
    }

    /// Los DN que da la norma.
    pub fn sizes(self) -> impl Iterator<Item = u16> {
        self.rows().iter().map(|r| r.0)
    }

    /// Diámetro exterior y espesor, mm.
    pub fn dims(self, dn: u16) -> Option<(f64, f64)> {
        self.rows().iter().find(|r| r.0 == dn).map(|r| (r.1, r.2))
    }

    /// Diámetro interior, mm.
    pub fn inner_mm(self, dn: u16) -> Option<f64> {
        self.dims(dn).map(|(od, e)| od - 2.0 * e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inner_diameter_comes_from_od_and_wall() {
        assert_eq!(DimStandard::Din11850S2.inner_mm(25), Some(26.0));
        assert_eq!(DimStandard::Pvc1452.inner_mm(7), None);
        for s in DimStandard::ALL {
            assert!(s.sizes().all(|dn| s.inner_mm(dn).is_some_and(|d| d > 0.0)));
        }
    }
}
