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
