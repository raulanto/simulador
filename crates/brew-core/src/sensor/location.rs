//! Dónde se lee o se opera un instrumento, que fija la forma de su burbuja ISA-5.1: círculo
//! (instrumento discreto), círculo en un cuadrado (pantalla compartida, DCS), rombo en un
//! cuadrado (PLC) o hexágono (función de computadora); y la línea central: sin línea en campo,
//! continua en el tablero principal, doble en un tablero auxiliar y discontinua detrás del
//! tablero.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Location {
    #[default]
    Field,
    Panel,
    /// Tablero auxiliar o local, accesible al operador.
    Auxiliary,
    /// Detrás del tablero o en un gabinete, no accesible al operador.
    BehindPanel,
    Dcs,
    Plc,
    /// Función de computadora (cálculo, supervisión).
    Computer,
}

/// La forma del contorno de la burbuja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BubbleShape {
    Circle,
    CircleInSquare,
    DiamondInSquare,
    Hexagon,
}

/// La línea central de la burbuja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BubbleLine {
    None,
    Solid,
    Double,
    Dashed,
}

impl Location {
    pub const ALL: [Self; 7] = [
        Self::Field,
        Self::Panel,
        Self::Auxiliary,
        Self::BehindPanel,
        Self::Dcs,
        Self::Plc,
        Self::Computer,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Field => "Campo",
            Self::Panel => "Tablero principal",
            Self::Auxiliary => "Tablero auxiliar",
            Self::BehindPanel => "Detrás del tablero",
            Self::Dcs => "Sistema de control (DCS)",
            Self::Plc => "Controlador lógico (PLC)",
            Self::Computer => "Función de computadora",
        }
    }

    /// La forma en palabras, para la leyenda.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Field => "círculo sin línea",
            Self::Panel => "círculo con línea continua",
            Self::Auxiliary => "círculo con línea doble",
            Self::BehindPanel => "círculo con línea discontinua",
            Self::Dcs => "círculo en un cuadrado, con línea",
            Self::Plc => "rombo en un cuadrado, con línea",
            Self::Computer => "hexágono con línea",
        }
    }

    pub fn shape(self) -> BubbleShape {
        match self {
            Self::Dcs => BubbleShape::CircleInSquare,
            Self::Plc => BubbleShape::DiamondInSquare,
            Self::Computer => BubbleShape::Hexagon,
            _ => BubbleShape::Circle,
        }
    }

    pub fn line(self) -> BubbleLine {
        match self {
            Self::Field => BubbleLine::None,
            Self::Auxiliary => BubbleLine::Double,
            Self::BehindPanel => BubbleLine::Dashed,
            _ => BubbleLine::Solid,
        }
    }

    pub fn is_field(&self) -> bool {
        *self == Self::Field
    }
}
