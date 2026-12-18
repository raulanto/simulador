//! Color RGB guardado como texto `#rrggbb` en el archivo de proyecto.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Color(pub u32);

impl Color {
    pub fn rgb(self) -> u32 {
        self.0 & 0xFF_FFFF
    }

    /// Lee `#rrggbb` o `rrggbb`.
    pub fn parse(text: &str) -> Option<Color> {
        let hex = text.trim().trim_start_matches('#');
        (hex.len() == 6)
            .then(|| u32::from_str_radix(hex, 16).ok())
            .flatten()
            .map(Color)
    }
}

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Color::parse(&text).ok_or_else(|| format!("color «{text}»: se espera #rrggbb"))
    }
}

impl From<Color> for String {
    fn from(c: Color) -> String {
        format!("#{:06x}", c.rgb())
    }
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{:06x}", self.rgb())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_prints_hex() {
        assert_eq!(Color::parse("#1a2B3c"), Some(Color(0x1a2b3c)));
        assert_eq!(Color::parse("1a2b3c"), Some(Color(0x1a2b3c)));
        assert_eq!(Color::parse("#12345"), None);
        assert_eq!(Color::parse("#zzzzzz"), None);
        assert_eq!(Color(0x00ff00).to_string(), "#00ff00");
    }
}
