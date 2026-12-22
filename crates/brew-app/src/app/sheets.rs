//! Acciones de la pestaña «Hojas de cálculo»: elegir celdas, escribir desde la barra de
//! fórmula, insertar o quitar filas y columnas, copiar y pegar (las referencias relativas se
//! corren como en una hoja de cálculo), congelar y exportar a CSV.

use std::collections::BTreeMap;

use brew_core::formula::{Axis, CellRef, Evaluator, Spreadsheet, Value, cell_name, rewrite};
use brew_core::{Command, EditCommand, ElementId, Plant};
use gpui::{ClipboardItem, Context};

use super::PlantWindow;
use super::formulas::{SHEET_BAR, SHEET_NAME};

/// Valor de cada celda con contenido, calculado con la planta como está.
pub fn values(plant: &Plant, s: &Spreadsheet) -> BTreeMap<(u32, u32), Value> {
    let env = plant.formula_env();
    let mut ev = Evaluator::new(&env);
    s.entries()
        .map(|(c, r, _)| ((c, r), ev.cell(&s.name, c, r)))
        .collect()
}

impl PlantWindow {
    fn sheet_now(&self) -> Option<&Spreadsheet> {
        let plant = self.plant.as_ref().ok()?;
        let id = self.formulas.sheet.as_ref()?;
        plant.project.formulas.sheet_by_id(id)
    }

    fn edit_sheet(&mut self, c: EditCommand) -> bool {
        self.run(Command::Edit(c));
        self.status.is_none()
    }

    pub fn sheet_new(&mut self, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let f = &plant.project.formulas;
        let id = f.next_id("hoja");
        let name = (1..)
            .map(|n| format!("Hoja{n}"))
            .find(|n| f.sheet(n).is_none())
            .unwrap_or_else(|| id.0.clone());
        let sheet = Box::new(Spreadsheet::new(id.clone(), name));
        if self.edit_sheet(EditCommand::SetSpreadsheet { sheet }) {
            self.sheet_pick(id, cx);
        }
    }

    pub fn sheet_pick(&mut self, id: ElementId, cx: &mut Context<Self>) {
        self.formulas.sheet = Some(id.clone());
        self.formulas.at = (0, 0);
        self.formulas.anchor = None;
        if let Some(s) = self.sheet_now() {
            let name = s.name.clone();
            let frozen = s.frozen;
            self.set_text(SHEET_NAME, name, cx);
            if frozen && !self.formulas.frozen.contains_key(&id) {
                self.sheet_snapshot();
            }
        }
        self.sheet_load_bar(cx);
    }

    fn sheet_snapshot(&mut self) {
        let (Ok(plant), Some(id)) = (&self.plant, self.formulas.sheet.clone()) else {
            return;
        };
        if let Some(s) = plant.project.formulas.sheet_by_id(&id) {
            let v = values(plant, s);
            self.formulas.frozen.insert(id, v);
        }
    }

    fn sheet_load_bar(&mut self, cx: &mut Context<Self>) {
        let (c, r) = self.formulas.at;
        let raw = self
            .sheet_now()
            .and_then(|s| s.get(c, r))
            .unwrap_or_default()
            .to_string();
        self.set_text(SHEET_BAR, raw, cx);
    }

    /// Elige una celda; con `extend` estira el rango desde la elegida.
    pub fn sheet_select(&mut self, col: u32, row: u32, extend: bool, cx: &mut Context<Self>) {
        let f = &mut self.formulas;
        if extend {
            f.anchor = f.anchor.or(Some(f.at));
        } else {
            f.anchor = None;
        }
        f.at = (col, row);
        self.sheet_load_bar(cx);
    }

    /// Mueve la celda elegida con las flechas.
    pub fn sheet_move(&mut self, dc: i64, dr: i64, extend: bool, cx: &mut Context<Self>) {
        let (c, r) = self.formulas.at;
        let (cols, rows) = self.sheet_now().map_or((1, 1), |s| (s.cols, s.rows));
        let c = (i64::from(c) + dc).clamp(0, i64::from(cols.max(1)) - 1) as u32;
        let r = (i64::from(r) + dr).clamp(0, i64::from(rows.max(1)) - 1) as u32;
        self.sheet_select(c, r, extend, cx);
    }

    /// Guarda lo escrito en la barra en la celda elegida y baja una fila.
    pub fn sheet_commit(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.formulas.sheet.clone() else {
            return;
        };
        let raw = self
            .form
            .field(SHEET_BAR)
            .map(|f| f.read(cx).text().to_string())
            .unwrap_or_default();
        let (c, r) = self.formulas.at;
        if self
            .sheet_now()
            .and_then(|s| s.get(c, r))
            .unwrap_or_default()
            == raw
        {
            self.sheet_move(0, 1, false, cx);
            return;
        }
        let cells = vec![(cell_name(c, r), raw)];
        if self.edit_sheet(EditCommand::SetCells {
            sheet_id: id,
            cells,
        }) {
            self.sheet_move(0, 1, false, cx);
        }
    }

    pub fn sheet_clear(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.formulas.sheet.clone() else {
            return;
        };
        let (c0, r0, c1, r1) = self.formulas.range();
        let Some(s) = self.sheet_now() else { return };
        let cells: Vec<(String, String)> = s
            .entries()
            .filter(|(c, r, _)| (c0..=c1).contains(c) && (r0..=r1).contains(r))
            .map(|(c, r, _)| (cell_name(c, r), String::new()))
            .collect();
        if !cells.is_empty()
            && self.edit_sheet(EditCommand::SetCells {
                sheet_id: id,
                cells,
            })
        {
            self.sheet_load_bar(cx);
        }
    }

    /// Inserta antes de lo elegido o lo quita, tantas filas o columnas como abarca.
    pub fn sheet_shift(&mut self, axis: Axis, insert: bool, cx: &mut Context<Self>) {
        let Some(id) = self.formulas.sheet.clone() else {
            return;
        };
        let (c0, r0, c1, r1) = self.formulas.range();
        let (at, n) = match axis {
            Axis::Rows => (r0, r1 - r0 + 1),
            Axis::Cols => (c0, c1 - c0 + 1),
        };
        let count = if insert { i64::from(n) } else { -i64::from(n) };
        if self.edit_sheet(EditCommand::ShiftSheet {
            sheet_id: id,
            axis,
            at,
            count,
        }) {
            self.formulas.anchor = None;
            self.sheet_load_bar(cx);
        }
    }

    /// Agranda la hoja visible: 10 filas o 2 columnas más.
    pub fn sheet_grow(&mut self, axis: Axis) {
        let Some(mut s) = self.sheet_now().cloned() else {
            return;
        };
        match axis {
            Axis::Rows => s.rows += 10,
            Axis::Cols => s.cols += 2,
        }
        self.edit_sheet(EditCommand::SetSpreadsheet { sheet: Box::new(s) });
    }

    pub fn sheet_rename(&mut self, cx: &mut Context<Self>) {
        let Some(mut s) = self.sheet_now().cloned() else {
            return;
        };
        s.name = self.form.text(SHEET_NAME, cx);
        self.edit_sheet(EditCommand::SetSpreadsheet { sheet: Box::new(s) });
    }

    pub fn sheet_freeze(&mut self) {
        let Some(mut s) = self.sheet_now().cloned() else {
            return;
        };
        s.frozen = !s.frozen;
        let id = s.id.clone();
        if s.frozen {
            self.sheet_snapshot();
        } else {
            self.formulas.frozen.remove(&id);
        }
        self.edit_sheet(EditCommand::SetSpreadsheet { sheet: Box::new(s) });
    }

    pub fn sheet_remove(&mut self) {
        let Some(id) = self.formulas.sheet.clone() else {
            return;
        };
        if self.edit_sheet(EditCommand::RemoveSpreadsheet {
            sheet_id: id.clone(),
        }) {
            self.formulas.sheet = None;
            self.formulas.frozen.remove(&id);
        }
    }

    /// Copia el rango: adentro con sus fórmulas, y al portapapeles del sistema separado por
    /// tabuladores.
    pub fn sheet_copy(&mut self, cx: &mut Context<Self>) {
        let (c0, r0, c1, r1) = self.formulas.range();
        let Some(s) = self.sheet_now() else { return };
        let rows: Vec<Vec<String>> = (r0..=r1)
            .map(|r| {
                (c0..=c1)
                    .map(|c| s.get(c, r).unwrap_or_default().to_string())
                    .collect()
            })
            .collect();
        let tsv = rows
            .iter()
            .map(|r| r.join("\t"))
            .collect::<Vec<_>>()
            .join("\n");
        cx.write_to_clipboard(ClipboardItem::new_string(tsv));
        self.formulas.clipboard = Some(((c0, r0), rows));
        self.status = Some(format!("Copiadas {} celdas", (c1 - c0 + 1) * (r1 - r0 + 1)));
    }

    /// Pega en la celda elegida. Si es lo que se copió aquí, las referencias relativas se
    /// corren con la distancia; si viene de otro programa, el texto va tal cual.
    pub fn sheet_paste(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.formulas.sheet.clone() else {
            return;
        };
        let (c0, r0) = self.formulas.at;
        let system = cx.read_from_clipboard().and_then(|c| c.text());
        let (from, rows) = match (&self.formulas.clipboard, system) {
            (Some((from, rows)), Some(text))
                if rows
                    .iter()
                    .map(|r| r.join("\t"))
                    .collect::<Vec<_>>()
                    .join("\n")
                    == text =>
            {
                (Some(*from), rows.clone())
            }
            (_, Some(text)) => (
                None,
                text.lines()
                    .map(|l| l.split('\t').map(str::to_string).collect())
                    .collect(),
            ),
            (Some((from, rows)), None) => (Some(*from), rows.clone()),
            (None, None) => return,
        };
        let own = self.sheet_now().map(|s| s.name.clone()).unwrap_or_default();
        let mut cells = Vec::new();
        for (dr, row) in rows.iter().enumerate() {
            for (dc, raw) in row.iter().enumerate() {
                let (c, r) = (c0 + dc as u32, r0 + dr as u32);
                let raw = match from {
                    Some((fc, fr)) if raw.trim_start().starts_with('=') => {
                        let (dx, dy) =
                            (i64::from(c0) - i64::from(fc), i64::from(r0) - i64::from(fr));
                        moved(raw, &own, dx, dy)
                    }
                    _ => raw.clone(),
                };
                cells.push((cell_name(c, r), raw));
            }
        }
        if self.edit_sheet(EditCommand::SetCells {
            sheet_id: id,
            cells,
        }) {
            self.sheet_load_bar(cx);
        }
    }

    /// Valores calculados de la hoja en CSV, en la carpeta de exportación del historial.
    pub fn sheet_csv(&mut self) {
        let (Ok(plant), Some(s)) = (&self.plant, self.sheet_now()) else {
            return;
        };
        let v = match self.formulas.frozen.get(&s.id) {
            Some(v) => v.clone(),
            None => values(plant, s),
        };
        let mut out = String::new();
        for r in 0..s.rows {
            let line: Vec<String> = (0..s.cols)
                .map(|c| {
                    let t = v.get(&(c, r)).map_or(String::new(), Value::display);
                    if t.contains([';', '"', '\n']) {
                        format!("\"{}\"", t.replace('"', "\"\""))
                    } else {
                        t
                    }
                })
                .collect();
            out.push_str(line.join(";").trim_end_matches(';'));
            out.push('\n');
        }
        let dir = self
            .history_ui
            .export_dir
            .clone()
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let path = dir.join(format!("{}.csv", s.name.replace(['/', '\\', ':'], "-")));
        self.status = Some(match std::fs::write(&path, out) {
            Ok(()) => format!("Hoja exportada a {}", path.display()),
            Err(e) => format!("No se pudo escribir {}: {e}", path.display()),
        });
    }
}

/// Corre las referencias relativas `dx` columnas y `dy` filas; lo que cae fuera es #REF!.
fn moved(raw: &str, own: &str, dx: i64, dy: i64) -> String {
    let go = |c: CellRef| -> Option<CellRef> {
        let col = if c.abs_col {
            i64::from(c.col)
        } else {
            i64::from(c.col) + dx
        };
        let row = if c.abs_row {
            i64::from(c.row)
        } else {
            i64::from(c.row) + dy
        };
        (col >= 0 && row >= 0).then_some(CellRef {
            col: col as u32,
            row: row as u32,
            ..c
        })
    };
    rewrite(raw, Some(own), &|_, a, b| {
        let a = go(a)?;
        match b {
            Some(b) => Some((a, Some(go(b)?))),
            None => Some((a, None)),
        }
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn pasting_moves_relative_references_only() {
        assert_eq!(super::moved("=A1+$B$2+C$3", "H", 1, 2), "=B3+$B$2+D$3");
        assert_eq!(super::moved("=SUMA(A1:B2)", "H", 0, 1), "=SUMA(A2:B3)");
        assert_eq!(super::moved("=A1", "H", -1, 0), "=#REF!");
    }
}
