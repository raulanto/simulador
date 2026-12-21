//! Estado de la interfaz entre sesiones (anchos de paneles, capas, encuadre del plano): un texto
//! por clave, que la app arma y lee. No es parte del proyecto ni de su historia: se pisa al
//! guardar y se borra con el proyecto.

use rusqlite::OptionalExtension;

use crate::error::DbError;
use crate::workspace::Workspace;

/// Clave del estado de la interfaz propio de un proyecto (se borra con él).
pub fn project_ui_key(id: &str) -> String {
    format!("proyecto:{id}")
}

impl Workspace {
    /// Lo guardado bajo `key`, si hay.
    pub fn ui_state(&self, key: &str) -> Result<Option<String>, DbError> {
        Ok(self
            .conn
            .query_row("SELECT value FROM ui_state WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()?)
    }

    /// Guarda `value` bajo `key`, en lugar de lo que hubiera.
    pub fn set_ui_state(&mut self, key: &str, value: &str) -> Result<(), DbError> {
        self.conn.execute(
            "INSERT INTO ui_state (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [key, value],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_last_value() -> Result<(), DbError> {
        let mut ws = Workspace::in_memory()?;
        assert_eq!(ws.ui_state("app")?, None);
        ws.set_ui_state("app", "{\"a\":1}")?;
        ws.set_ui_state("app", "{\"a\":2}")?;
        assert_eq!(ws.ui_state("app")?.as_deref(), Some("{\"a\":2}"));
        Ok(())
    }
}
