//! Significado fijo de los colores de estado y severidad. No se usan para decorar.

use brew_core::{EquipmentState, Severity};
use ely_gpui_component::data_display::Tone;

pub fn state_tone(state: EquipmentState) -> Tone {
    match state {
        EquipmentState::On => Tone::Success,
        EquipmentState::Off => Tone::Neutral,
        EquipmentState::Pending => Tone::Info,
        EquipmentState::Fault => Tone::Danger,
        EquipmentState::Blocked => Tone::Warning,
    }
}

pub fn severity_tone(severity: Severity) -> Tone {
    match severity {
        Severity::Info => Tone::Info,
        Severity::Warning => Tone::Warning,
        Severity::Critical => Tone::Danger,
    }
}

/// Color elegido por el usuario para un equipo o tubería (decorativo, no de estado).
pub fn user_color(c: brew_core::Color) -> gpui::Hsla {
    gpui::rgb(c.rgb()).into()
}

pub fn from_hsla(h: gpui::Hsla) -> brew_core::Color {
    let c = gpui::Rgba::from(h);
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    brew_core::Color((byte(c.r) << 16) | (byte(c.g) << 8) | byte(c.b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_colors_round_trip() {
        for c in [0x000000, 0xffffff, 0x336699, 0xcc8800] {
            assert_eq!(
                from_hsla(user_color(brew_core::Color(c))),
                brew_core::Color(c)
            );
        }
    }
}
