//! Configuración de la aplicación (no del proyecto): un registro tipado de ajustes (`DEFS`)
//! del que salen la vista, el buscador y el restablecer. Se guarda como JSON en la base del
//! espacio de trabajo (`ui_state`, clave `prefs`); un valor que falta o no vale queda en su
//! predeterminado. Lo que cambia el resultado de una simulación vive en el proyecto, no aquí.

use serde::{Deserialize, Serialize};

pub const KEY: &str = "prefs";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    Appearance,
    Startup,
    Files,
    Performance,
    Data,
    About,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::Appearance,
        Category::Startup,
        Category::Files,
        Category::Performance,
        Category::Data,
        Category::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::Appearance => "Apariencia",
            Category::Startup => "Inicio",
            Category::Files => "Archivos y paneles",
            Category::Performance => "Rendimiento",
            Category::Data => "Datos y registro",
            Category::About => "Acerca de",
        }
    }

    /// Solo con «Avanzado» encendido.
    pub fn advanced(self) -> bool {
        matches!(self, Category::Performance | Category::Data)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Basic,
    Advanced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Toggle,
    /// Valor guardado y su texto.
    Choice(&'static [(&'static str, &'static str)]),
    /// Sin valor guardado: datos o acciones que la vista pinta por su id.
    Info,
}

pub struct Def {
    pub id: &'static str,
    pub name: &'static str,
    pub help: &'static str,
    pub category: Category,
    pub level: Level,
    pub kind: Kind,
}

mod defs;

pub use defs::DEFS;

/// Los valores guardados. `serde(default)`: lo que falta queda en su predeterminado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: String,
    pub scale: String,
    pub density: String,
    pub reduced_motion: bool,
    pub jellyfish: bool,
    pub high_contrast: bool,
    pub color_blind: bool,
    pub scrollbars: bool,
    pub show_splash: bool,
    pub threads: String,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: "claro".into(),
            scale: "100".into(),
            density: "estandar".into(),
            reduced_motion: false,
            jellyfish: true,
            high_contrast: false,
            color_blind: false,
            scrollbars: false,
            show_splash: true,
            threads: "0".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Bool(bool),
    Text(String),
}

pub fn find(id: &str) -> Option<&'static Def> {
    DEFS.iter().find(|d| d.id == id)
}

impl Prefs {
    /// Lo guardado en la base; si falta la clave, `old_splash` viene del estado de la app
    /// anterior (el ajuste estaba allí) para no perderlo al moverlo.
    pub fn load(saved: Option<&str>, old_splash: Option<bool>) -> Self {
        match saved.and_then(|s| serde_json::from_str::<Prefs>(s).ok()) {
            Some(p) => p.sanitized(),
            None => Prefs {
                show_splash: old_splash.unwrap_or(true),
                ..Prefs::default()
            },
        }
    }

    /// Cada opción fuera de su lista vuelve a su predeterminado.
    pub fn sanitized(mut self) -> Self {
        let d = Prefs::default();
        for def in DEFS {
            if let (Kind::Choice(opts), Some(Value::Text(v))) = (def.kind, self.get(def.id))
                && !opts.iter().any(|(k, _)| *k == v)
                && let Some(back) = d.get(def.id)
            {
                let _ = self.set(def.id, back);
            }
        }
        self
    }

    fn slot(&mut self, id: &str) -> Option<Slot<'_>> {
        Some(match id {
            "tema" => Slot::Text(&mut self.theme),
            "escala" => Slot::Text(&mut self.scale),
            "densidad" => Slot::Text(&mut self.density),
            "movimiento" => Slot::Bool(&mut self.reduced_motion),
            "medusas" => Slot::Bool(&mut self.jellyfish),
            "contraste" => Slot::Bool(&mut self.high_contrast),
            "daltonismo" => Slot::Bool(&mut self.color_blind),
            "barras" => Slot::Bool(&mut self.scrollbars),
            "bienvenida" => Slot::Bool(&mut self.show_splash),
            "hilos" => Slot::Text(&mut self.threads),
            _ => return None,
        })
    }

    /// Valor de un ajuste guardado; `None` para uno de información o desconocido.
    pub fn get(&self, id: &str) -> Option<Value> {
        let mut me = self.clone();
        me.slot(id).map(|s| match s {
            Slot::Bool(b) => Value::Bool(*b),
            Slot::Text(t) => Value::Text(t.clone()),
        })
    }

    /// Cambia un ajuste; rechaza un tipo distinto o una opción que no está en su lista.
    pub fn set(&mut self, id: &str, v: Value) -> Result<(), String> {
        let def = find(id).ok_or_else(|| format!("no hay ajuste «{id}»"))?;
        if let (Kind::Choice(opts), Value::Text(t)) = (def.kind, &v)
            && !opts.iter().any(|(k, _)| k == t)
        {
            return Err(format!("«{t}» no es una opción de «{}»", def.name));
        }
        match (self.slot(id), v) {
            (Some(Slot::Bool(b)), Value::Bool(v)) => *b = v,
            (Some(Slot::Text(t)), Value::Text(v)) => *t = v,
            _ => return Err(format!("valor que no corresponde a «{}»", def.name)),
        }
        Ok(())
    }

    pub fn is_default(&self, id: &str) -> bool {
        self.get(id) == Prefs::default().get(id)
    }

    pub fn reset(&mut self, id: &str) {
        if let Some(v) = Prefs::default().get(id) {
            let _ = self.set(id, v);
        }
    }

    pub fn reset_category(&mut self, c: Category) {
        for d in DEFS.iter().filter(|d| d.category == c) {
            self.reset(d.id);
        }
    }

    /// Ajustes avanzados con un valor distinto del predeterminado.
    pub fn advanced_changed(&self) -> usize {
        DEFS.iter()
            .filter(|d| {
                d.level == Level::Advanced && self.get(d.id).is_some() && !self.is_default(d.id)
            })
            .count()
    }

    /// Hilos pedidos; `None`: automático.
    pub fn thread_limit(&self) -> Option<usize> {
        self.threads.parse::<usize>().ok().filter(|n| *n > 0)
    }

    pub fn scale_factor(&self) -> f32 {
        self.scale.parse::<f32>().map_or(1.0, |p| p / 100.0)
    }
}

enum Slot<'a> {
    Bool(&'a mut bool),
    Text(&'a mut String),
}

/// Sin mayúsculas ni acentos, para buscar «diseno» y encontrar «Diseño».
fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Ajustes cuyo nombre, ayuda o categoría tienen todas las palabras de `q`.
pub fn search(q: &str) -> Vec<&'static Def> {
    let words: Vec<String> = fold(q).split_whitespace().map(str::to_string).collect();
    DEFS.iter()
        .filter(|d| {
            let hay = fold(&format!("{} {} {}", d.name, d.help, d.category.label()));
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .collect()
}

#[cfg(test)]
mod tests;
