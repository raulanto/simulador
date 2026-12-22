//! Motor de fórmulas (ADR 0010): sintaxis de hoja de cálculo en español, variables con nombre
//! del proyecto, hojas con referencias A1, funciones de matemáticas, estadística, lógica,
//! ingeniería y de la planta (TAG, KPI, ESTADISTICA, EXISTENCIA, CORRIDA, REPLICAS, PARAM,
//! CARGA_ELECTRICA), errores tipo hoja de cálculo y detección de ciclos. Sin dependencias.
//!
//! Los números van en la unidad del SI de lo que miden (como el dominio); la unidad de una
//! variable es la con que se muestra.
// shortcut: no se hace análisis dimensional (sumar °C con L no falla); agregarlo si se pide
// con unidades por valor.

mod assist;
mod builtin;
mod check;
mod cost_fns;
pub mod docs;
mod engineering;
mod error;
mod eval;
mod lex;
mod parse;
mod refs;
mod sheet;
mod shift;
mod system;
mod usage;
mod value;

#[cfg(test)]
mod tests;

pub use assist::{Suggestion, call_at, suggestions};
pub use check::{Field, mentions, names_in, problems};
pub use docs::{FUNCTIONS, FunctionDoc, Group};
pub use error::{ErrorKind, FormulaError};
pub use eval::{Env, Evaluator, NoEnv};
pub use lex::{Tok, Token, scan};
pub use parse::{BinOp, Expr, parse};
pub use refs::{CellRef, MAX_COLS, MAX_ROWS, cell_name, col_name, parse_cell, sheet_text};
pub use sheet::{Formula, Formulas, Spreadsheet};
pub use shift::{Axis, rewrite};
pub use system::PlantEnv;
pub use usage::{conditions, usage};
pub use value::{Value, literal, parse_number, plain};
