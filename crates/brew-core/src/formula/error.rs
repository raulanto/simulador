//! Errores de fórmula con los códigos de una hoja de cálculo y su motivo en español.

use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorKind {
    /// División entre cero.
    Div0,
    /// Referencia a una celda, hoja o fila que no existe (o se borró).
    Ref,
    /// Nombre de función, variable, tag o material desconocido.
    Name,
    /// Tipo de dato equivocado (texto donde va un número).
    Value,
    /// Sin dato disponible (sensor sin lectura, sin lote abierto…).
    NotAvailable,
    /// Número fuera de dominio (raíz de negativo, logaritmo de cero).
    Num,
    /// Referencia circular.
    Cycle,
    /// La fórmula no se puede leer.
    Syntax,
}

impl ErrorKind {
    pub const ALL: [ErrorKind; 8] = [
        Self::Div0,
        Self::Ref,
        Self::Name,
        Self::Value,
        Self::NotAvailable,
        Self::Num,
        Self::Cycle,
        Self::Syntax,
    ];

    /// El código como lo escribe una hoja de cálculo.
    pub fn code(self) -> &'static str {
        match self {
            Self::Div0 => "#DIV/0!",
            Self::Ref => "#REF!",
            Self::Name => "#NAME?",
            Self::Value => "#VALUE!",
            Self::NotAvailable => "#N/A",
            Self::Num => "#NUM!",
            Self::Cycle => "#CICLO!",
            Self::Syntax => "#ERROR!",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        let up = code.to_uppercase();
        Self::ALL.into_iter().find(|k| k.code() == up)
    }

    /// Qué significa, para la ayuda.
    pub fn meaning(self) -> &'static str {
        match self {
            Self::Div0 => "división entre cero",
            Self::Ref => "referencia a una celda u hoja que no existe",
            Self::Name => "nombre desconocido",
            Self::Value => "tipo de dato equivocado",
            Self::NotAvailable => "sin dato disponible",
            Self::Num => "número fuera de dominio",
            Self::Cycle => "referencia circular",
            Self::Syntax => "la fórmula no se puede leer",
        }
    }
}

/// Un error con su motivo y, si es de sintaxis, el byte donde está.
#[derive(Debug, Clone, PartialEq)]
pub struct FormulaError {
    pub kind: ErrorKind,
    pub message: String,
    pub at: Option<usize>,
}

impl FormulaError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            at: None,
        }
    }

    pub fn syntax(message: impl Into<String>, at: usize) -> Self {
        Self {
            kind: ErrorKind::Syntax,
            message: message.into(),
            at: Some(at),
        }
    }
}

impl fmt::Display for FormulaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind.code(), self.message)
    }
}

impl std::error::Error for FormulaError {}
