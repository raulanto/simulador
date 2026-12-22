//! Pestañas «Fórmulas» y «Hojas de cálculo» (ADR 0010): la variable en edición, lo que se
//! completa en el cursor y la hoja abierta con su celda elegida. Todo cambio va al dominio por
//! `EditCommand` (con deshacer); aquí solo se arma el borrador.

use std::collections::BTreeMap;

use brew_core::formula::{Formula, Suggestion, Value};
use brew_core::{Command, EditCommand, ElementId};
use gpui::Context;

use super::PlantWindow;

pub const FX_NAME: &str = "fx-nombre";
pub const FX_EXPR: &str = "fx-formula";
pub const FX_UNIT: &str = "fx-unidad";
pub const FX_DESC: &str = "fx-descripcion";
pub const FX_SEARCH: &str = "fx-buscar";
pub const SHEET_BAR: &str = "hoja-barra";
pub const SHEET_NAME: &str = "hoja-nombre";

pub fn formula_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        (FX_NAME, "temperatura_objetivo"),
        (FX_EXPR, "=TAG(\"TT-101\")-65"),
        (FX_UNIT, "°C"),
        (FX_DESC, "Para qué sirve"),
        (FX_SEARCH, "Buscar función, variable o tag"),
        (SHEET_BAR, "Valor o =fórmula; Intro guarda"),
        (SHEET_NAME, "Nombre de la hoja"),
    ]
    .into_iter()
}

/// Lo copiado de una hoja: la esquina de donde salió y sus filas de celdas en texto.
pub type Copied = ((u32, u32), Vec<Vec<String>>);

#[derive(Default)]
pub struct FormulaUi {
    /// Variable en edición; `None` con el editor abierto: una nueva.
    pub editing: Option<ElementId>,
    pub open: bool,
    pub kpi: bool,
    /// Hoja abierta, celda elegida y el otro extremo de un rango.
    pub sheet: Option<ElementId>,
    pub at: (u32, u32),
    pub anchor: Option<(u32, u32)>,
    /// Valores congelados por hoja: se muestran sin recalcular.
    pub frozen: BTreeMap<ElementId, BTreeMap<(u32, u32), Value>>,
    /// Lo copiado: la esquina de donde salió y sus filas de celdas en texto.
    pub clipboard: Option<Copied>,
    /// Foco de la cuadrícula, para moverse con las flechas.
    pub grid_focus: Option<gpui::FocusHandle>,
}

impl FormulaUi {
    /// Rango elegido: (col0, row0, col1, row1).
    pub fn range(&self) -> (u32, u32, u32, u32) {
        let (a, b) = (self.at, self.anchor.unwrap_or(self.at));
        (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))
    }
}

impl PlantWindow {
    pub fn formula_new(&mut self, cx: &mut Context<Self>) {
        self.formulas.editing = None;
        self.formulas.open = true;
        self.formulas.kpi = false;
        self.form.clear(&[FX_NAME, FX_EXPR, FX_UNIT, FX_DESC], cx);
    }

    pub fn formula_pick(&mut self, id: ElementId, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let Some(f) = plant
            .project
            .formulas
            .variables
            .iter()
            .find(|f| f.id == id)
            .cloned()
        else {
            return;
        };
        self.formulas.editing = Some(id);
        self.formulas.open = true;
        self.formulas.kpi = f.kpi;
        self.set_text(FX_NAME, f.name, cx);
        self.set_text(FX_EXPR, f.expr, cx);
        self.set_text(FX_UNIT, f.unit, cx);
        self.set_text(FX_DESC, f.description, cx);
    }

    /// La variable como está escrita.
    pub fn formula_draft(&self, cx: &gpui::App) -> Formula {
        let id = self
            .formulas
            .editing
            .clone()
            .unwrap_or_else(|| match &self.plant {
                Ok(p) => p.project.formulas.next_id("var"),
                Err(_) => ElementId::new("var-001"),
            });
        let mut f = Formula::new(id, self.form.text(FX_NAME, cx), self.form.text(FX_EXPR, cx));
        f.unit = self.form.text(FX_UNIT, cx);
        f.description = self.form.text(FX_DESC, cx);
        f.kpi = self.formulas.kpi;
        f
    }

    pub fn formula_save(&mut self, cx: &mut Context<Self>) {
        let f = self.formula_draft(cx);
        let id = f.id.clone();
        self.run(Command::Edit(EditCommand::SetFormula {
            formula: Box::new(f),
        }));
        if self.status.is_none() {
            self.formulas.editing = Some(id);
        }
    }

    pub fn formula_remove(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.formulas.editing.clone() else {
            self.formulas.open = false;
            return;
        };
        self.run(Command::Edit(EditCommand::RemoveFormula { formula_id: id }));
        if self.status.is_none() {
            self.formula_new(cx);
            self.formulas.open = false;
        }
    }

    /// Reemplaza lo escrito en el cursor por la sugerencia y deja el cursor detrás.
    pub fn formula_complete(&mut self, key: &'static str, s: &Suggestion, cx: &mut Context<Self>) {
        let Some(field) = self.form.field(key).cloned() else {
            return;
        };
        field.update(cx, |f, cx| {
            let mut text = f.text().to_string();
            if s.range.end > text.len() {
                return;
            }
            text.replace_range(s.range.clone(), &s.insert);
            let at = s.range.start + s.insert.len();
            f.set_text(text, cx);
            f.select(at..at, cx);
        });
    }

    /// Escribe en el cursor del campo (desde el catálogo).
    pub fn formula_insert(&mut self, key: &'static str, text: &str, cx: &mut Context<Self>) {
        if let Some(field) = self.form.field(key).cloned() {
            field.update(cx, |f, cx| {
                if f.text().is_empty() && !text.starts_with('=') {
                    f.insert("=", cx);
                }
                f.insert(text, cx);
            });
        }
    }
}
