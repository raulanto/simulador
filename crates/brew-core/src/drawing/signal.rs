//! Líneas de señal ISA-5.1 entre instrumentos, o entre un instrumento y un equipo (la válvula
//! o el motor que manda). Cada tipo tiene su trazo en el plano y en la leyenda.

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SignalKind {
    /// Conexión al proceso o enlace mecánico: línea fina continua.
    Process,
    /// Señal eléctrica: discontinua.
    #[default]
    Electric,
    /// Neumática: continua con dos rayas cruzadas cada tramo.
    Pneumatic,
    /// Tubo capilar: continua con cruces (X).
    Capillary,
    /// Hidráulica: continua con «L».
    Hydraulic,
    /// Enlace de datos o software (bus de campo, sistema compartido): con círculos.
    Software,
    /// Enlace inalámbrico o por radio: ondulada.
    Wireless,
}

impl SignalKind {
    pub const ALL: [Self; 7] = [
        Self::Process,
        Self::Electric,
        Self::Pneumatic,
        Self::Capillary,
        Self::Hydraulic,
        Self::Software,
        Self::Wireless,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Process => "Conexión al proceso",
            Self::Electric => "Eléctrica",
            Self::Pneumatic => "Neumática",
            Self::Capillary => "Capilar",
            Self::Hydraulic => "Hidráulica",
            Self::Software => "Datos o software",
            Self::Wireless => "Inalámbrica",
        }
    }

    /// Cómo se dibuja, en palabras (para la leyenda y la guía).
    pub fn stroke(self) -> &'static str {
        match self {
            Self::Process => "línea fina continua",
            Self::Electric => "línea discontinua",
            Self::Pneumatic => "continua con dos rayas cruzadas (//)",
            Self::Capillary => "continua con cruces (×)",
            Self::Hydraulic => "continua con «L»",
            Self::Software => "continua con círculos (o)",
            Self::Wireless => "línea ondulada",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SignalLine {
    pub id: ElementId,
    /// Sensor o equipo donde nace la señal.
    pub from: ElementId,
    /// Sensor o equipo que la recibe.
    pub to: ElementId,
    pub kind: SignalKind,
}
