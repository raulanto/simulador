//! Insertar o quitar filas y columnas, y renombrar hojas, reescribiendo las referencias de
//! todas las fórmulas del libro como una hoja de cálculo: lo que se mueve se sigue, y una
//! referencia a algo borrado queda «#REF!». Un rango que pierde un extremo se encoge.

use super::lex::{Tok, scan};
use super::refs::{CellRef, MAX_COLS, MAX_ROWS, parse_cell};
use super::sheet::Formulas;
use crate::id::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Axis {
    Rows,
    Cols,
}

/// Cambia una referencia (hoja, celda y fin del rango); `None` la vuelve #REF!.
pub type Remap<'a> =
    dyn Fn(&str, CellRef, Option<CellRef>) -> Option<(CellRef, Option<CellRef>)> + 'a;

/// Reescribe las referencias de `src`. `own` es la hoja de las referencias sin hoja (ninguna
/// en una variable). `f` recibe la hoja y el rango (una celda es un rango de un solo
/// extremo) y devuelve el nuevo, o `None` si se borró.
pub fn rewrite(src: &str, own: Option<&str>, f: &Remap) -> String {
    let toks = scan(src);
    let mut out = String::new();
    let mut last = 0;
    let mut i = 0;
    let cell_at = |k: usize| match toks.get(k).map(|t| &t.tok) {
        Some(Tok::Ident(s)) => parse_cell(s),
        _ => None,
    };
    while i < toks.len() {
        let (sheet, first) = match (&toks[i].tok, toks.get(i + 1).map(|t| &t.tok)) {
            (Tok::Ident(s) | Tok::Quoted(s), Some(Tok::Bang)) if cell_at(i + 2).is_some() => {
                (Some(s.clone()), i + 2)
            }
            (Tok::Ident(_), next) if !matches!(next, Some(Tok::LParen | Tok::Bang)) => (None, i),
            _ => {
                i += 1;
                continue;
            }
        };
        let Some(mut a) = cell_at(first) else {
            i += 1;
            continue;
        };
        let (b, end) = match (toks.get(first + 1).map(|t| &t.tok), cell_at(first + 2)) {
            (Some(Tok::Colon), Some(b)) => (Some(b), first + 2),
            _ => (None, first),
        };
        let Some(on) = sheet.as_deref().or(own) else {
            i = end + 1;
            continue;
        };
        a.sheet = sheet.clone();
        let b = b.map(|mut b| {
            b.sheet = None;
            b
        });
        let text = match f(on, a, b) {
            Some((a, Some(b))) => format!("{}:{}", a.text(), b.text()),
            Some((a, None)) => a.text(),
            None => "#REF!".into(),
        };
        out.push_str(&src[last..toks[i].start]);
        out.push_str(&text);
        last = toks[end].end;
        i = end + 1;
    }
    out.push_str(&src[last..]);
    out
}

fn coord(c: &CellRef, axis: Axis) -> u32 {
    match axis {
        Axis::Rows => c.row,
        Axis::Cols => c.col,
    }
}

fn with(mut c: CellRef, axis: Axis, v: u32) -> CellRef {
    match axis {
        Axis::Rows => c.row = v,
        Axis::Cols => c.col = v,
    }
    c
}

/// Nueva posición tras insertar (`n > 0`) o quitar (`n < 0`) en `at`; `None` si se borró.
fn moved(v: u32, at: u32, n: i64) -> Option<u32> {
    if n >= 0 {
        return Some(if v >= at { v + n as u32 } else { v });
    }
    let gone = (-n) as u32;
    if v < at {
        Some(v)
    } else if v < at + gone {
        None
    } else {
        Some(v - gone)
    }
}

fn shift_range(
    a: CellRef,
    b: Option<CellRef>,
    axis: Axis,
    at: u32,
    n: i64,
) -> Option<(CellRef, Option<CellRef>)> {
    let Some(b) = b else {
        return moved(coord(&a, axis), at, n).map(|v| (with(a, axis, v), None));
    };
    let (lo, hi) = (
        coord(&a, axis).min(coord(&b, axis)),
        coord(&a, axis).max(coord(&b, axis)),
    );
    let lo2 = moved(lo, at, n);
    let hi2 = moved(hi, at, n);
    let (lo2, hi2) = match (lo2, hi2) {
        (Some(l), Some(h)) => (l, h),
        // El rango pierde el principio: empieza donde quedó lo que seguía.
        (None, Some(h)) => (at, h),
        // Pierde el final: termina antes de lo borrado.
        (Some(l), None) => (l, at.checked_sub(1)?),
        (None, None) => return None,
    };
    if lo2 > hi2 {
        return None;
    }
    Some((with(a, axis, lo2), Some(with(b, axis, hi2))))
}

impl Formulas {
    fn rewrite_all(&mut self, f: &Remap) {
        for v in &mut self.variables {
            v.expr = rewrite(&v.expr, None, f);
        }
        for s in &mut self.sheets {
            let own = s.name.clone();
            for raw in s.cells.values_mut() {
                if raw.trim_start().starts_with('=') {
                    *raw = rewrite(raw, Some(&own), f);
                }
            }
        }
    }

    /// Inserta (`n > 0`) o quita (`n < 0`) `|n|` filas o columnas desde `at` en la hoja.
    pub fn shift(
        &mut self,
        sheet_id: &ElementId,
        axis: Axis,
        at: u32,
        n: i64,
    ) -> Result<(), String> {
        let Some(i) = self.sheets.iter().position(|s| &s.id == sheet_id) else {
            return Err(format!("no hay hoja {sheet_id}"));
        };
        let limit = match axis {
            Axis::Rows => MAX_ROWS,
            Axis::Cols => MAX_COLS,
        };
        if n == 0 || n.unsigned_abs() > u64::from(limit) || at >= limit {
            return Err("cantidad fuera de rango".into());
        }
        let name = self.sheets[i].name.to_lowercase();
        self.rewrite_all(&|on, a, b| {
            if on.to_lowercase() == name {
                shift_range(a, b, axis, at, n)
            } else {
                Some((a, b))
            }
        });
        let s = &mut self.sheets[i];
        let cells = std::mem::take(&mut s.cells);
        for (key, raw) in cells {
            let Some(c) = parse_cell(&key) else { continue };
            if let Some(v) = moved(coord(&c, axis), at, n).filter(|v| *v < limit) {
                s.cells.insert(with(c, axis, v).text(), raw);
            }
        }
        let size = match axis {
            Axis::Rows => &mut s.rows,
            Axis::Cols => &mut s.cols,
        };
        *size = (i64::from(*size) + n).clamp(1, i64::from(limit)) as u32;
        Ok(())
    }

    /// Cambia el nombre de una hoja y de sus referencias en todo el libro.
    pub fn rename_sheet(&mut self, sheet_id: &ElementId, name: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() || name.contains(['!', '\'', '[', ']', ':', '*', '?', '/', '\\']) {
            return Err(
                "el nombre de la hoja no puede estar vacío ni llevar ! ' [ ] : * ? / \\".into(),
            );
        }
        if self
            .sheets
            .iter()
            .any(|s| &s.id != sheet_id && s.name.to_lowercase() == name.to_lowercase())
        {
            return Err(format!("ya hay una hoja «{name}»"));
        }
        let Some(i) = self.sheets.iter().position(|s| &s.id == sheet_id) else {
            return Err(format!("no hay hoja {sheet_id}"));
        };
        let old = self.sheets[i].name.to_lowercase();
        let new = name.to_string();
        self.rewrite_all(&|on, mut a, b| {
            if a.sheet.is_some() && on.to_lowercase() == old {
                a.sheet = Some(new.clone());
            }
            Some((a, b))
        });
        self.sheets[i].name = new;
        Ok(())
    }
}
