//! Banco de símbolos: la categoría elegida, el buscador y colocar en el plano con dos clics
//! (la tarjeta y el punto). Lo que se crea lo decide el dominio (\`library::command_at\`).

use brew_core::drawing::library::{SymbolCategory, command_at, symbol};
use gpui::Context;

use super::{PlantWindow, Tool};

/// Campo del buscador del banco.
pub const SEARCH: &str = "banco-buscar";

pub fn bank_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [(SEARCH, "Buscar en español o inglés")].into_iter()
}

#[derive(Default)]
pub struct BankState {
    /// Categoría elegida; \`None\`: todas.
    pub category: Option<SymbolCategory>,
}

impl PlantWindow {
    /// Clic en una tarjeta: la herramienta queda lista para soltarlo (otro clic en ella la suelta).
    pub fn pick_symbol(&mut self, key: &'static str) {
        if self.tool == Tool::Place(key) {
            self.set_tool(Tool::Select);
            self.status = None;
            return;
        }
        self.set_tool(Tool::Place(key));
        let name = symbol(key).map_or(key, |s| s.name);
        self.status = Some(format!(
            "{name}: clic en el plano para colocarlo (Esc termina)"
        ));
    }

    /// Clic en el plano con un símbolo elegido.
    pub fn place_symbol(&mut self, key: &'static str, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let Some(at) = self.pid.draw.pop() else {
            return;
        };
        match command_at(&plant.project, key, at) {
            Ok(command) => {
                let before = plant.project.equipment.len();
                self.edit(command);
                // Lo recién colocado queda elegido para seguir con el inspector.
                if let Ok(plant) = &self.plant
                    && plant.project.equipment.len() > before
                    && let Some(e) = plant.project.equipment.last()
                {
                    self.select(e.id.clone(), false);
                }
            }
            Err(why) => self.status = Some(why),
        }
        cx.notify();
    }
}
