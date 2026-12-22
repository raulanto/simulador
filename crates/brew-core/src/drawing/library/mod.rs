//! Banco de símbolos del P&ID: cada símbolo con su nombre en español, el nombre en inglés para
//! buscar, su categoría y lo que crea al colocarlo (un equipo con su modelo, un instrumento de
//! una variable o una marca del dibujo). Los dibujos están en la app, por clave; se siguen
//! ISO 10628-2, ISA-5.1 e IEC 60617 como guía.

mod drop;
mod entries;

use crate::equipment::EquipmentKind;
use crate::sensor::SensorKind;

pub use drop::command_at;
pub use entries::SYMBOLS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymbolCategory {
    Valves,
    Pumps,
    Vessels,
    HeatExchangers,
    Compressors,
    Piping,
    Instruments,
    Motors,
    Safety,
    Solids,
    Misc,
    Annotations,
    FlowElements,
    Electrical,
    Process,
}

impl SymbolCategory {
    pub const ALL: [Self; 15] = [
        Self::Valves,
        Self::Pumps,
        Self::Vessels,
        Self::HeatExchangers,
        Self::Compressors,
        Self::Piping,
        Self::Instruments,
        Self::Motors,
        Self::Safety,
        Self::Solids,
        Self::Misc,
        Self::Annotations,
        Self::FlowElements,
        Self::Electrical,
        Self::Process,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Valves => "Válvulas",
            Self::Pumps => "Bombas",
            Self::Vessels => "Recipientes",
            Self::HeatExchangers => "Intercambiadores de calor",
            Self::Compressors => "Compresores",
            Self::Piping => "Tuberías",
            Self::Instruments => "Instrumentos",
            Self::Motors => "Motores",
            Self::Safety => "Seguridad",
            Self::Solids => "Sólidos",
            Self::Misc => "Varios",
            Self::Annotations => "Anotaciones",
            Self::FlowElements => "Elementos de caudal",
            Self::Electrical => "Eléctrico",
            Self::Process => "Cervecería",
        }
    }

    /// Etiqueta corta de la esquina de la tarjeta.
    pub fn short(self) -> &'static str {
        match self {
            Self::Valves => "VÁLV",
            Self::Pumps => "BOMB",
            Self::Vessels => "RECIP",
            Self::HeatExchangers => "INTERC",
            Self::Compressors => "COMPR",
            Self::Piping => "TUB",
            Self::Instruments => "INSTR",
            Self::Motors => "MOT",
            Self::Safety => "SEG",
            Self::Solids => "SÓL",
            Self::Misc => "VAR",
            Self::Annotations => "ANOT",
            Self::FlowElements => "CAUD",
            Self::Electrical => "ELÉC",
            Self::Process => "PROC",
        }
    }
}

/// Lo que crea un símbolo al colocarlo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// Un equipo con este modelo, prefijo de etiqueta y tamaño en mm.
    Equipment {
        kind: EquipmentKind,
        prefix: &'static str,
        size: (f64, f64),
    },
    /// Un instrumento de esta variable, montado en el equipo o la tubería donde se suelta.
    Instrument(SensorKind),
    /// Una marca del dibujo (anotación con el símbolo).
    Note,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Symbol {
    pub key: &'static str,
    pub name: &'static str,
    /// Nombre en inglés, para buscar.
    pub en: &'static str,
    pub category: SymbolCategory,
    pub place: Place,
    /// Texto dentro del símbolo (letras ISA, «M», «VSD», «FC»), si lleva.
    pub label: &'static str,
}

pub fn symbol(key: &str) -> Option<&'static Symbol> {
    SYMBOLS.iter().find(|s| s.key == key)
}

/// Los de la categoría (`None`: todos) que contienen `query` en español o inglés.
pub fn search(category: Option<SymbolCategory>, query: &str) -> Vec<&'static Symbol> {
    let q = query.trim().to_lowercase();
    SYMBOLS
        .iter()
        .filter(|s| category.is_none_or(|c| s.category == c))
        .filter(|s| {
            q.is_empty() || s.name.to_lowercase().contains(&q) || s.en.to_lowercase().contains(&q)
        })
        .collect()
}

pub fn count(category: SymbolCategory) -> usize {
    SYMBOLS.iter().filter(|s| s.category == category).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_every_category_has_symbols() {
        for (i, s) in SYMBOLS.iter().enumerate() {
            assert!(SYMBOLS[i + 1..].iter().all(|o| o.key != s.key), "{}", s.key);
        }
        for c in SymbolCategory::ALL {
            assert!(count(c) > 0, "{c:?}");
        }
        assert_eq!(count(SymbolCategory::Valves), 24);
        assert_eq!(count(SymbolCategory::Instruments), 31);
    }

    #[test]
    fn search_finds_by_spanish_or_english_name() {
        let by_es = search(None, "compuerta");
        assert!(by_es.iter().any(|s| s.key == "valvula-compuerta"));
        let by_en = search(Some(SymbolCategory::Pumps), "gear");
        assert_eq!(by_en.len(), 1);
    }
}
