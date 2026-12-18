/// Cuántos segundos de simulación corren por segundo de reloj.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Speed {
    #[default]
    X1,
    X10,
    X60,
    X600,
}

impl Speed {
    pub const ALL: [Self; 4] = [Self::X1, Self::X10, Self::X60, Self::X600];

    pub fn factor(self) -> u32 {
        match self {
            Self::X1 => 1,
            Self::X10 => 10,
            Self::X60 => 60,
            Self::X600 => 600,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::X1 => "×1",
            Self::X10 => "×10",
            Self::X60 => "×60",
            Self::X600 => "×600",
        }
    }
}
