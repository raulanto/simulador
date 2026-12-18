//! Respuestas de la consola a las órdenes de almacén, lotes, usuarios y solicitudes.

use brew_core::console::Request;

use super::PlantWindow;
use super::dock::Said;
use crate::views::store_text::{batch_lines, request_lines, stock_lines, trace_lines};

impl PlantWindow {
    /// `None` si `request` no es de este grupo.
    pub(super) fn answer_store(&mut self, request: &Request) -> Option<Vec<Said>> {
        let Ok(plant) = &self.plant else { return None };
        let p = &plant.project;
        let lines = match request {
            Request::Stock(only) => {
                let mut out = stock_lines(p, only.as_ref());
                out.extend(
                    p.inventory
                        .warnings(plant.today())
                        .iter()
                        .map(|w| format!("⚠ {}", w.describe())),
                );
                out
            }
            Request::Batch => batch_lines(plant),
            Request::Trace(q) => trace_lines(p, q),
            Request::Requests => {
                let r = request_lines(plant);
                if r.is_empty() {
                    vec!["Sin solicitudes pendientes.".into()]
                } else {
                    r
                }
            }
            Request::User(None) => vec![self.user_line()],
            Request::User(Some(id)) => {
                self.user = id.clone();
                vec![format!("Ahora operas como {}.", self.user_line())]
            }
            _ => return None,
        };
        Some(lines.into_iter().map(Said::Answer).collect())
    }

    /// «Nombre (Rol)» del usuario activo.
    pub fn user_line(&self) -> String {
        let Ok(plant) = &self.plant else {
            return self.user.0.clone();
        };
        let p = &plant.project;
        match p.user(&self.user) {
            Some(u) => format!(
                "{} ({})",
                u.name,
                p.role(&u.role).map_or("sin rol", |r| r.name.as_str())
            ),
            None => self.user.0.clone(),
        }
    }
}
