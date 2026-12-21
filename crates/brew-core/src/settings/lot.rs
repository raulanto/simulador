//! Reglas de lote (ADR 0005): el código del lote interno sale del formato del proyecto, y el
//! lote del proveedor se valida al recibir.

use jiff::civil::Date;

use super::Settings;

/// Marcas del formato: `{prefijo}`, `{n}` (contador de 4 cifras), `{fecha}` (AAAA-MM-DD),
/// `{aammdd}`, `{material}` (código del material) y `{almacen}` (código del almacén).
pub const LOT_TOKENS: [&str; 6] = ["prefijo", "n", "fecha", "aammdd", "material", "almacen"];

impl Settings {
    /// El lote interno número `n` con el formato del proyecto.
    pub fn lot_code(&self, n: u32, date: Date, material: &str, warehouse: &str) -> String {
        let yymmdd = format!(
            "{:02}{:02}{:02}",
            date.year().rem_euclid(100),
            date.month(),
            date.day()
        );
        self.store
            .lot_format
            .replace("{prefijo}", &self.store.lot_prefix)
            .replace("{n}", &format!("{n:04}"))
            .replace("{fecha}", &date.to_string())
            .replace("{aammdd}", &yymmdd)
            .replace("{material}", material)
            .replace("{almacen}", warehouse)
    }

    /// La primera marca `{…}` que el formato no conoce.
    pub fn unknown_lot_token(&self) -> Option<String> {
        let f = &self.store.lot_format;
        f.match_indices('{').find_map(|(i, _)| {
            let rest = &f[i + 1..];
            let token = rest.split('}').next().unwrap_or(rest);
            (!LOT_TOKENS.contains(&token)).then(|| format!("{{{token}}}"))
        })
    }
}

/// Lote del proveedor: de 1 a 40 caracteres, letras, números, espacio y `- _ / .`.
pub fn supplier_lot_problem(lot: &str) -> Option<String> {
    let t = lot.trim();
    if t.is_empty() || t.chars().count() > 40 {
        return Some("el lote del proveedor va de 1 a 40 caracteres".into());
    }
    t.chars()
        .find(|c| !(c.is_alphanumeric() || " -_/.".contains(*c)))
        .map(|c| format!("el lote del proveedor no admite «{c}»"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_and_supplier_lots() {
        let mut s = Settings::default();
        let day = jiff::civil::date(2026, 3, 9);
        assert_eq!(s.lot_code(2, day, "MAL", "AP"), "L-0002");
        s.store.lot_format = "{prefijo}{aammdd}-{material}-{almacen}-{n}".into();
        assert_eq!(s.lot_code(12, day, "MAL", "AP"), "L260309-MAL-AP-0012");
        assert_eq!(s.unknown_lot_token(), None);
        s.store.lot_format = "{prefijo}-{n}-{turno}".into();
        assert_eq!(s.unknown_lot_token().as_deref(), Some("{turno}"));
        assert_eq!(supplier_lot_problem("MB-2026/03.1"), None);
        assert!(supplier_lot_problem(" ").is_some());
        assert!(supplier_lot_problem("A;B").is_some());
    }
}
