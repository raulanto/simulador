//! Hojas de cálculo del proyecto y el bloque que guarda variables y hojas.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::refs::{cell_name, parse_cell};
use crate::id::ElementId;

/// Variable con nombre: se usa por su nombre en cualquier fórmula del proyecto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Formula {
    pub id: ElementId,
    pub name: String,
    /// Texto de la fórmula; el «=» del principio es opcional.
    pub expr: String,
    /// Unidad con que se muestra; el valor es el que da la fórmula.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unit: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Se muestra como KPI propio del proyecto.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kpi: bool,
}

impl Formula {
    pub fn new(id: ElementId, name: impl Into<String>, expr: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            expr: expr.into(),
            unit: String::new(),
            description: String::new(),
            kpi: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spreadsheet {
    pub id: ElementId,
    pub name: String,
    /// Tamaño visible; una fórmula puede leer más allá (vacío).
    pub rows: u32,
    pub cols: u32,
    /// Contenido por celda «A1»: valor escrito o fórmula que empieza con «=».
    #[serde(default)]
    pub cells: BTreeMap<String, String>,
    /// Congelada: la interfaz deja de recalcular con la simulación.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub frozen: bool,
}

impl Spreadsheet {
    pub fn new(id: ElementId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            rows: 30,
            cols: 8,
            cells: BTreeMap::new(),
            frozen: false,
        }
    }

    pub fn get(&self, col: u32, row: u32) -> Option<&str> {
        self.cells.get(&cell_name(col, row)).map(String::as_str)
    }

    /// Escribe una celda; vacía la quita. Agranda la hoja si hace falta.
    pub fn set(&mut self, col: u32, row: u32, raw: &str) {
        let key = cell_name(col, row);
        if raw.trim().is_empty() {
            self.cells.remove(&key);
        } else {
            self.cells.insert(key, raw.to_string());
            self.rows = self.rows.max(row + 1);
            self.cols = self.cols.max(col + 1);
        }
    }

    /// Celdas con contenido: (columna, fila, texto).
    pub fn entries(&self) -> impl Iterator<Item = (u32, u32, &str)> {
        self.cells
            .iter()
            .filter_map(|(k, v)| parse_cell(k).map(|c| (c.col, c.row, v.as_str())))
    }
}

/// Variables y hojas del proyecto (esquema 21, ADR 0010).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Formulas {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variables: Vec<Formula>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sheets: Vec<Spreadsheet>,
}

impl Formulas {
    pub fn is_empty(&self) -> bool {
        self.variables.is_empty() && self.sheets.is_empty()
    }

    pub fn variable(&self, name: &str) -> Option<&Formula> {
        self.variables
            .iter()
            .find(|f| f.name.to_lowercase() == name.to_lowercase())
    }

    pub fn sheet(&self, name: &str) -> Option<&Spreadsheet> {
        self.sheets
            .iter()
            .find(|s| s.name.to_lowercase() == name.to_lowercase())
    }

    pub fn sheet_by_id(&self, id: &ElementId) -> Option<&Spreadsheet> {
        self.sheets.iter().find(|s| &s.id == id)
    }

    /// Un id `prefix-NNN` libre entre variables y hojas.
    pub fn next_id(&self, prefix: &str) -> ElementId {
        (1..)
            .map(|n| ElementId::new(format!("{prefix}-{n:03}")))
            .find(|id| {
                self.variables.iter().all(|f| &f.id != id)
                    && self.sheets.iter().all(|s| &s.id != id)
            })
            .unwrap_or_else(|| ElementId::new(prefix))
    }
}
