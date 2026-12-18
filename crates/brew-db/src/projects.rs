//! Proyectos del espacio de trabajo: crear desde una plantilla, abrir, guardar, duplicar,
//! archivar, importar y exportar `.brew.json`. Cada escritura va en una transacción.

use std::path::Path;

use brew_core::Project;
use rusqlite::{OptionalExtension, params};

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
}

impl Workspace {
    pub fn projects(&self, include_archived: bool) -> Result<Vec<ProjectRow>, DbError> {
        let mut q = self.conn.prepare(
            "SELECT id, name, kind, template, archived, updated FROM projects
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
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// El proyecto, migrado al esquema actual si se guardó con uno anterior.
    pub fn load(&self, id: &str) -> Result<Project, DbError> {
        let doc: String = self
            .conn
            .query_row("SELECT document FROM projects WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .optional()?
            .ok_or_else(|| DbError::UnknownProject(id.into()))?;
        Ok(brew_store::from_str(&doc)?)
    }

    /// Guarda el proyecto entero, validado, o no guarda nada.
    pub fn save(&mut self, id: &str, project: &Project) -> Result<(), DbError> {
        let doc = brew_store::to_string(project)?;
        let tx = self.conn.transaction()?;
        let n = tx.execute(
            "UPDATE projects SET name = ?2, document = ?3, updated = datetime('now') WHERE id = ?1",
            params![id, project.name, doc],
        )?;
        if n == 0 {
            return Err(DbError::UnknownProject(id.into()));
        }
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
        self.conn.execute(
            "INSERT INTO projects (id, name, kind, template, document) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                id,
                project.name,
                kind,
                template,
                brew_store::to_string(project)?
            ],
        )?;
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

    fn row(&self, id: &str) -> Result<ProjectRow, DbError> {
        self.projects(true)?
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(|| DbError::UnknownProject(id.into()))
    }
}
