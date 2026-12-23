//! Proyectos del espacio de trabajo: crear desde una plantilla, abrir, guardar, duplicar,
//! archivar, importar y exportar `.brew.json`. Cada escritura va en una transacción.

use std::path::Path;

use brew_core::Project;
use rusqlite::params;

use crate::error::DbError;
use crate::workspace::Workspace;

#[derive(Debug, Clone, PartialEq)]
pub struct ProjectRow {
    pub id: String,
    pub name: String,
    pub kind: String,
    /// Plantilla de la que salió, si salió de una.
    pub template: Option<String>,
    pub archived: bool,
    pub updated: String,
    pub summary: crate::summary::Summary,
}

impl Workspace {
    pub fn projects(&self, include_archived: bool) -> Result<Vec<ProjectRow>, DbError> {
        let mut q = self.conn.prepare(
            "SELECT id, name, kind, template, archived, updated, document FROM projects
             WHERE archived = 0 OR ?1 ORDER BY updated DESC, name",
        )?;
        let rows = q.query_map([include_archived], |r| {
            Ok(ProjectRow {
                id: r.get(0)?,
                name: r.get(1)?,
                kind: r.get(2)?,
                template: r.get(3)?,
                archived: r.get(4)?,
                updated: r.get(5)?,
                summary: crate::summary::summary(&r.get::<_, String>(6)?),
            })
        })?;
        let mut rows: Vec<ProjectRow> = rows.collect::<Result<_, _>>()?;
        // El resumen sale del documento unido; la columna vieja solo si no hay partes.
        for row in &mut rows {
            if let Some(doc) = crate::parts::read(&self.conn, &row.id)? {
                row.summary = crate::summary::summary(&doc.to_string());
            }
        }
        Ok(rows)
    }

    /// El proyecto, migrado al esquema actual si se guardó con uno anterior.
    pub fn load(&self, id: &str) -> Result<Project, DbError> {
        let doc = crate::parts::document(&self.conn, id)?
            .ok_or_else(|| DbError::UnknownProject(id.into()))?;
        Ok(brew_store::from_value(doc)?)
    }

    /// Guarda el proyecto, validado, o no guarda nada: en una transacción, solo las partes
    /// que cambiaron.
    pub fn save(&mut self, id: &str, project: &Project) -> Result<(), DbError> {
        project.validate().map_err(brew_store::StoreError::from)?;
        let tx = self.conn.transaction()?;
        let n = tx.execute(
            "UPDATE projects SET name = ?2, updated = datetime('now') WHERE id = ?1",
            params![id, project.name],
        )?;
        if n == 0 {
            return Err(DbError::UnknownProject(id.into()));
        }
        crate::parts::write(&tx, id, project)?;
        crate::tables::sync(&tx, id, project)?;
        crate::history::record_all(&tx, id, project)?;
        tx.commit()?;
        Ok(())
    }

    /// Agrega un proyecto nuevo y devuelve su id.
    pub fn create(
        &self,
        project: &Project,
        kind: &str,
        template: Option<&str>,
    ) -> Result<String, DbError> {
        let id = self.free_id("projects", &project.name)?;
        // `&self`: la transacción no se anida con otra (nadie más la abre aquí).
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO projects (id, name, kind, template, document) VALUES (?1, ?2, ?3, ?4, '')",
            params![id, project.name, kind, template],
        )?;
        project.validate().map_err(brew_store::StoreError::from)?;
        crate::parts::write(&tx, &id, project)?;
        crate::tables::sync(&tx, &id, project)?;
        tx.commit()?;
        Ok(id)
    }

    pub fn create_from_template(&self, template_id: &str, name: &str) -> Result<String, DbError> {
        let (row, mut project) = self.template(template_id)?;
        project.name = name.into();
        self.create(&project, &row.kind, Some(&row.id))
    }

    pub fn duplicate(&self, id: &str) -> Result<String, DbError> {
        let mut project = self.load(id)?;
        let row = self.row(id)?;
        project.name = format!("{} (copia)", project.name);
        self.create(&project, &row.kind, row.template.as_deref())
    }

    /// Archivar oculta el proyecto de la lista; no borra nada (su bitácora es solo de agregar).
    pub fn set_archived(&self, id: &str, archived: bool) -> Result<(), DbError> {
        let n = self.conn.execute(
            "UPDATE projects SET archived = ?2 WHERE id = ?1",
            params![id, archived],
        )?;
        if n == 0 {
            return Err(DbError::UnknownProject(id.into()));
        }
        Ok(())
    }

    /// Importa un `.brew.json` de cualquier versión de esquema.
    pub fn import(&self, path: impl AsRef<Path>) -> Result<String, DbError> {
        self.create(&brew_store::load(path)?, "Importado", None)
    }

    pub fn export(&self, id: &str, path: impl AsRef<Path>) -> Result<(), DbError> {
        Ok(brew_store::save(path, &self.load(id)?)?)
    }

    /// Importa un paquete `.brewproj` como proyecto nuevo, con id propio: nunca sobrescribe.
    pub fn import_package(&self, dir: impl AsRef<Path>) -> Result<String, DbError> {
        self.create(
            &brew_store::package::import(dir.as_ref())?,
            "Importado",
            None,
        )
    }

    fn row(&self, id: &str) -> Result<ProjectRow, DbError> {
        self.projects(true)?
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(|| DbError::UnknownProject(id.into()))
    }
}

impl Workspace {
    /// Cambia el nombre en la lista y en el documento.
    pub fn rename(&mut self, id: &str, name: &str) -> Result<(), DbError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(DbError::Invalid("el proyecto necesita nombre".into()));
        }
        let mut p = self.load(id)?;
        p.name = name.into();
        self.save(id, &p)
    }

    /// Borra el proyecto y su bitácora. Pide escribir el nombre exacto, para no borrar uno por
    /// accidente (sobre todo la cervecería base).
    pub fn delete(&mut self, id: &str, typed_name: &str) -> Result<(), DbError> {
        let row = self.row(id)?;
        if typed_name.trim() != row.name {
            return Err(DbError::Invalid(format!(
                "escribe «{}» exactamente para borrarlo",
                row.name
            )));
        }
        let tx = self.conn.transaction()?;
        // La bitácora solo se borra junto con su proyecto: el disparador lo permite cuando el
        // proyecto ya no está, y la llave foránea se revisa al confirmar.
        tx.pragma_update(None, "defer_foreign_keys", true)?;
        tx.execute("DELETE FROM projects WHERE id = ?1", [id])?;
        tx.execute("DELETE FROM events WHERE project_id = ?1", [id])?;
        crate::tables::drop_project(&tx, id)?;
        tx.execute(
            "DELETE FROM ui_state WHERE key = ?1",
            [crate::ui_state::project_ui_key(id)],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Crea el proyecto del asistente a partir de su plantilla y devuelve su id.
    pub fn create_project(&self, np: &brew_core::setup::NewProject) -> Result<String, DbError> {
        let (row, template) = self.template(&np.template)?;
        let project =
            brew_core::setup::build(np, &template).map_err(|e| DbError::Invalid(e.to_string()))?;
        let kind = match np.settings.general.industry.trim() {
            "" => row.kind,
            k => k.to_string(),
        };
        self.create(&project, &kind, Some(&row.id))
    }
}
