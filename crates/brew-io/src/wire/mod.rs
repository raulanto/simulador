//! Formato del mensaje (payload) separado del transporte: el mismo `Sample` sale en JSON, CSV o
//! registros Modbus, y cualquier `Transport` lo lleva.
//!
//! JSON, una línea por muestra (JSONL):
//! `{"tag":"TT-101","value":65.2,"unit":"Cel","quality":"good","ne107":"OK",
//!   "ts":"2026-01-01T00:00:01Z","seq":12}`
//! - `unit`: código UCUM; `value`: en esa unidad (SI del sensor).
//! - `quality`: good, uncertain o bad; `ne107`: OK, F, C, S o M.
//! - `ts`: ISO 8601 en UTC; `seq`: correlativo por sensor desde 1.

pub mod modbus;
mod text;
mod transport;

pub use text::{CSV_HEADER, csv, json};
pub use transport::{FileSink, Loopback, Transport};
