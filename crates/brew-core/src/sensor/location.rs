//! Dónde se lee el instrumento, como lo marca la burbuja ISA-5.1: sin línea en campo, línea
//! continua en el tablero principal y, dentro de un cuadrado, en el sistema de control (DCS).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Location {
    #[default]
    Field,
    Panel,
    Dcs,
}

impl Location {
    pub const ALL: [Self; 3] = [Self::Field, Self::Panel, Self::Dcs];

    pub fn label(self) -> &'static str {
        match self {
            Self::Field => "Campo",
            Self::Panel => "Tablero principal",
            Self::Dcs => "Sistema de control (DCS)",
        }
    }

    pub fn is_field(&self) -> bool {
        *self == Self::Field
    }
}
