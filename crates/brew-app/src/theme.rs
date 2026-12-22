//! Significado fijo de los colores de estado y severidad. No se usan para decorar.

use brew_core::{EquipmentState, Severity};
use ely_gpui_component::{
    data_display::Tone,
    theme::{Mode, Palette, Theme},
};
use gpui::{App, Hsla, rgb, rgba};

const ZINC_950: u32 = 0x09090B;

pub fn install(cx: &mut App) {
    Theme::set_palette(Mode::Light, Some(light_palette()), cx);
    Theme::set_palette(Mode::Dark, Some(dark_palette()), cx);
}

fn light_palette() -> Palette {
    let mut palette = Palette::light(false);
    palette.bg = color(0xF5F5F4);
    palette.surface = color(0xFAFAF9);
    palette.sunken = color(0xE7E5E4);
    palette.overlay = color(0xFAFAF9);
    palette.hover = color(0xE7E5E4);
    palette.active = color(0xD6D3D1);
    palette.border = color(0xD6D3D1);
    palette.border_strong = color(0xA8A29E);
    palette.fg = color(0x1C1917);
    palette.fg_muted = color(0x57534E);
    palette.fg_subtle = color(0x57534E);
    palette.accent = color(0x44403C);
    palette.accent_hover = color(0x292524);
    palette.on_accent = color(0xFAFAF9);
    palette.focus = color(0x57534E);
    palette.link = color(0x44403C);
    palette.selection = rgba(0x78716C40).into();
    palette.glass = rgba(0xFAFAF9B8).into();
    palette
}

fn dark_palette() -> Palette {
    let mut palette = Palette::dark(false);
    palette.bg = color(ZINC_950);
    palette.surface = color(0x18181B);
    palette.sunken = color(0x070709);
    palette.overlay = color(0x27272A);
    palette.hover = color(0x303036);
    palette.active = color(0x3F3F46);
    palette.border = color(0x27272A);
    palette.border_strong = color(0x52525B);
    palette.fg = color(0xFAFAFA);
    palette.fg_muted = color(0xD4D4D8);
    palette.fg_subtle = color(0xA1A1AA);
    palette.accent = color(0xE4E4E7);
    palette.accent_hover = color(0xFAFAF9);
    palette.on_accent = color(0x18181B);
    palette.focus = color(0xD4D4D8);
    palette.link = color(0xE4E4E7);
    palette.selection = rgba(0xD4D4D844).into();
    palette.glass = rgba(0x18181BB8).into();
    palette
}

fn color(hex: u32) -> Hsla {
    rgb(hex).into()
}

pub fn state_tone(state: EquipmentState) -> Tone {
    match state {
        EquipmentState::On => Tone::Success,
        EquipmentState::Off => Tone::Neutral,
        EquipmentState::Pending => Tone::Info,
        EquipmentState::Fault => Tone::Danger,
        EquipmentState::Blocked => Tone::Warning,
        // Parado a propósito: como bloqueado, pero no es un interbloqueo (ADR 0012).
        EquipmentState::Maintenance => Tone::Warning,
        EquipmentState::OffShift => Tone::Neutral,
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
    use ely_gpui_component::theme::contrast;

    #[test]
    fn user_colors_round_trip() {
        for c in [0x000000, 0xffffff, 0x336699, 0xcc8800] {
            assert_eq!(
                from_hsla(user_color(brew_core::Color(c))),
                brew_core::Color(c)
            );
        }
    }

    #[test]
    fn neutral_palettes_keep_text_legible_and_accents_contrasted() {
        for palette in [light_palette(), dark_palette()] {
            for background in [palette.bg, palette.surface, palette.sunken, palette.overlay] {
                assert!(contrast(palette.fg, background) >= 4.5);
                assert!(contrast(palette.fg_muted, background) >= 4.5);
                assert!(contrast(palette.fg_subtle, background) >= 4.5);
            }
            assert!(contrast(palette.on_accent, palette.accent) >= 4.5);
        }
        assert_eq!(dark_palette().bg, color(ZINC_950));
    }
}
