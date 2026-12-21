//! Cambios sin guardar en las pestañas de documento: cada pestaña recuerda cómo estaban los
//! campos al ponerse activa y cuáles se escribieron mientras lo estaba. La pestaña muestra el
//! punto de «sin guardar»; cerrarla pide un segundo cierre para descartar (sin diálogo). Un
//! cambio aceptado por el dominio con la pestaña activa la deja limpia.

use std::collections::{HashMap, HashSet};

use gpui::App;

use super::PlantWindow;
use super::store_form::Sheet;

#[derive(Default)]
pub struct Dirty {
    /// Texto de cada campo cuando la pestaña quedó limpia o se activó.
    snap: HashMap<Sheet, HashMap<&'static str, String>>,
    /// Campos escritos mientras la pestaña estaba activa.
    keys: HashMap<Sheet, HashSet<&'static str>>,
    /// La última pestaña activa vista.
    seen: Option<Sheet>,
    /// Un cambio se aceptó: la pestaña activa queda limpia.
    pub saved: bool,
    /// Pestaña con cambios que ya se intentó cerrar una vez.
    pub confirm: Option<Sheet>,
}

/// Claves cuyo texto difiere de la foto.
fn changed<'a>(
    now: &'a [(&'static str, String)],
    snap: &'a HashMap<&'static str, String>,
) -> impl Iterator<Item = &'static str> + 'a {
    now.iter()
        .filter(move |(k, t)| snap.get(k).is_some_and(|s| s != t))
        .map(|(k, _)| *k)
}

impl PlantWindow {
    fn field_texts(&self, cx: &App) -> Vec<(&'static str, String)> {
        self.form
            .fields
            .iter()
            .map(|(k, f)| (*k, f.read(cx).text().to_string()))
            .collect()
    }

    /// Se llama al pintar: toma la foto de la pestaña que se activa y anota lo escrito.
    pub fn track_dirty(&mut self, cx: &App) {
        let Some(sheet) = self.form.sheet else {
            self.dirty.seen = None;
            return;
        };
        let now = self.field_texts(cx);
        let d = &mut self.dirty;
        let fresh = d.seen != Some(sheet) || d.saved;
        if d.saved {
            d.keys.remove(&sheet);
            d.saved = false;
        }
        d.seen = Some(sheet);
        let keys = d.keys.entry(sheet).or_default();
        let snap = d.snap.entry(sheet).or_default();
        if fresh {
            // Lo que no se escribió aquí se toma como está (pudo cambiar en otra pestaña).
            for (k, t) in &now {
                if !keys.contains(k) {
                    snap.insert(*k, t.clone());
                }
            }
            return;
        }
        keys.extend(changed(&now, snap).collect::<Vec<_>>());
        // Lo que volvió a su texto original ya no cuenta.
        keys.retain(|k| now.iter().any(|(n, t)| n == k && snap.get(k) != Some(t)));
    }

    pub fn is_dirty(&self, sheet: Sheet) -> bool {
        self.dirty.keys.get(&sheet).is_some_and(|k| !k.is_empty())
    }

    /// Cierre pedido desde la pestaña: con cambios, el primero avisa y el segundo descarta.
    pub fn request_close(&mut self, sheet: Sheet) {
        if self.is_dirty(sheet) && self.dirty.confirm != Some(sheet) {
            self.dirty.confirm = Some(sheet);
            self.status = Some(format!(
                "«{}» tiene cambios sin guardar: ciérrala otra vez para descartarlos",
                self.sheet_title(sheet)
            ));
            return;
        }
        self.dirty.confirm = None;
        self.dirty.keys.remove(&sheet);
        self.dirty.snap.remove(&sheet);
        self.close_sheet(sheet);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_fields_that_differ_count() {
        let snap: HashMap<&'static str, String> =
            [("a", "1".to_string()), ("b", "x".to_string())].into();
        let now = vec![
            ("a", "1".to_string()),
            ("b", "y".to_string()),
            ("c", "z".to_string()),
        ];
        assert_eq!(changed(&now, &snap).collect::<Vec<_>>(), vec!["b"]);
    }
}
