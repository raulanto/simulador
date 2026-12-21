//! Catálogo del proyecto, en dos partes que no se mezclan (ADR 0002):
//! - `equipment`: tipos de equipo que se colocan en el plano, por clase según ISO 14224.
//! - `instrument`: tipos de instrumento (sensores) que se montan en un equipo, con su variable
//!   según ANSI/ISA-5.1, su magnitud según ISO 80000 y sus atributos según IEC 61987.

mod base_analysis;
mod base_instruments;
mod design;
mod equipment;
mod instrument;
pub mod isa;
pub mod isa_letters;

pub use base_instruments::{base_instruments, default_instrument};
pub use design::Design;
pub use equipment::{ComponentType, base_catalog, base_id};
pub use instrument::{Accuracy, InstrumentType, RtdClass, Signal};
