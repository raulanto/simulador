//! Referencias A1: columna en letras y fila desde 1 («B3», «$B$3»), con hoja opcional
//! («Costos!B3», «'Hoja 1'!B3»). Internamente columna y fila cuentan desde 0.

/// Hasta la columna XFD y la fila 1 048 576, como una hoja de cálculo.
pub const MAX_COLS: u32 = 16_384;
pub const MAX_ROWS: u32 = 1_048_576;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CellRef {
    pub sheet: Option<String>,
    pub col: u32,
    pub row: u32,
    pub abs_col: bool,
    pub abs_row: bool,
}

impl CellRef {
    pub fn at(col: u32, row: u32) -> Self {
        Self {
            sheet: None,
            col,
            row,
            abs_col: false,
            abs_row: false,
        }
    }

    /// Como se escribe, con hoja si la tiene.
    pub fn text(&self) -> String {
        let cell = format!(
            "{}{}{}{}",
            if self.abs_col { "$" } else { "" },
            col_name(self.col),
            if self.abs_row { "$" } else { "" },
            self.row + 1
        );
        match &self.sheet {
            Some(s) => format!("{}!{cell}", sheet_text(s)),
            None => cell,
        }
    }
}

/// «A», «Z», «AA»… para la columna `col` (desde 0).
pub fn col_name(col: u32) -> String {
    let mut n = col + 1;
    let mut out = Vec::new();
    while n > 0 {
        let r = (n - 1) % 26;
        out.push(char::from(b'A' + r as u8));
        n = (n - 1) / 26;
    }
    out.iter().rev().collect()
}

/// «B3» para columna 1 y fila 2.
pub fn cell_name(col: u32, row: u32) -> String {
    format!("{}{}", col_name(col), row + 1)
}

/// Nombre de hoja como va en una fórmula: entre comillas si no es una sola palabra.
pub fn sheet_text(name: &str) -> String {
    if !name.is_empty()
        && name.chars().all(|c| c.is_alphanumeric() || c == '_')
        && !name.starts_with(|c: char| c.is_ascii_digit())
    {
        name.to_string()
    } else {
        format!("'{name}'")
    }
}

/// Lee «B3» o «$B$3» (sin hoja). `None` si no es una celda dentro de los límites.
pub fn parse_cell(s: &str) -> Option<CellRef> {
    let b = s.as_bytes();
    let mut i = 0;
    let abs_col = b.first() == Some(&b'$');
    i += usize::from(abs_col);
    let letters = b[i..]
        .iter()
        .take_while(|c| c.is_ascii_alphabetic())
        .count();
    if !(1..=3).contains(&letters) {
        return None;
    }
    let col = b[i..i + letters].iter().fold(0u32, |acc, c| {
        acc * 26 + u32::from(c.to_ascii_uppercase() - b'A') + 1
    }) - 1;
    i += letters;
    let abs_row = b.get(i) == Some(&b'$');
    i += usize::from(abs_row);
    let digits = &s[i..];
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) || digits.starts_with('0') {
        return None;
    }
    let row: u32 = digits.parse().ok()?;
    (col < MAX_COLS && (1..=MAX_ROWS).contains(&row)).then_some(CellRef {
        sheet: None,
        col,
        row: row - 1,
        abs_col,
        abs_row,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_and_cells_round_trip() {
        assert_eq!(col_name(0), "A");
        assert_eq!(col_name(25), "Z");
        assert_eq!(col_name(26), "AA");
        assert_eq!(col_name(16_383), "XFD");
        for (s, col, row) in [
            ("A1", 0, 0),
            ("b3", 1, 2),
            ("AA10", 26, 9),
            ("XFD1", 16_383, 0),
        ] {
            let c = parse_cell(s).expect("celda");
            assert_eq!((c.col, c.row), (col, row), "{s}");
        }
        let abs = parse_cell("$C$4").expect("celda");
        assert!(abs.abs_col && abs.abs_row);
        assert_eq!(abs.text(), "$C$4");
        for bad in ["A0", "A", "1", "ABCD1", "XFE1", "A1B", "TT101x"] {
            assert!(parse_cell(bad).is_none(), "{bad}");
        }
        let mut r = CellRef::at(1, 1);
        r.sheet = Some("Hoja 1".into());
        assert_eq!(r.text(), "'Hoja 1'!B2");
    }
}
