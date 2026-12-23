//! Plantillas para empezar un proyecto: las de fábrica y las que se guardan desde un proyecto.

use brew_core::Project;
use rusqlite::{OptionalExtension, params};

use crate::error::DbError;
use crate::workspace::Workspace;

/// Una plantilla de fábrica: un `.brew.json` del repositorio, metido en el binario.
pub struct Builtin {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
    pub description: &'static str,
    json: &'static str,
}

impl Builtin {
    pub fn project(&self) -> Result<Project, DbError> {
        Ok(brew_store::from_str(self.json)?)
    }
}

pub const BUILTIN: &[Builtin] = &[
    Builtin {
        id: "vacio",
        name: "Proyecto vacío",
        kind: "Genérico",
        description: "Catálogo base de componentes, roles y usuarios; sin plano ni almacén.",
        json: include_str!("../../../projects/plantilla-vacia.brew.json"),
    },
    Builtin {
        id: "cerveceria-herms",
        name: "Cervecería casera HERMS (base)",
        kind: "Cervecería",
        description: "La planta completa: plano, sensores, interbloqueos, secuencias, almacén, receta y usuarios.",
        json: include_str!("../../../projects/plantilla-herms.brew.json"),
    },
    Builtin {
        id: "agua-simple",
        name: "Planta de agua simple",
        kind: "Tratamiento de agua",
        description: "Toma, cisterna, bomba y tanque de cloración con su propio catálogo y una secuencia.",
        json: include_str!("../../../projects/plantilla-agua.brew.json"),
    },
    Builtin {
        id: "banco",
        name: "Banco: sucursal con cajas",
        kind: "Servicios",
        description: "Fila única con tres cajas, fila máxima y paciencia de los clientes, KPIs y un experimento de jornada; para comparar con la teoría M/M/c. Valores de ejemplo.",
        json: include_str!("../../../projects/plantilla-banco.brew.json"),
    },
    Builtin {
        id: "urgencias",
        name: "Hospital: urgencias",
        kind: "Servicios",
        description: "Triage, choque y consulta con pacientes que se van sin ser atendidos, KPIs y un experimento de guardia. Valores de ejemplo.",
        json: include_str!("../../../projects/plantilla-urgencias.brew.json"),
    },
];

#[derive(Debug, Clone, PartialEq)]
pub struct TemplateRow {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub description: String,
    pub builtin: bool,
    /// Lo que trae, para la vista previa.
    pub summary: crate::summary::Summary,
}

impl Workspace {
    pub fn templates(&self) -> Result<Vec<TemplateRow>, DbError> {
        let mut q = self.conn.prepare(
            "SELECT id, name, kind, description, builtin, document FROM templates ORDER BY builtin DESC, name",
        )?;
        let rows = q.query_map([], |r| {
            Ok(TemplateRow {
                id: r.get(0)?,
                name: r.get(1)?,
                kind: r.get(2)?,
                description: r.get(3)?,
                builtin: r.get(4)?,
                summary: crate::summary::summary(&r.get::<_, String>(5)?),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// La plantilla como proyecto, ya migrado al esquema actual.
    pub fn template(&self, id: &str) -> Result<(TemplateRow, Project), DbError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, name, kind, description, builtin, document FROM templates WHERE id = ?1",
                [id],
                |r| {
                    let doc: String = r.get(5)?;
                    let row = TemplateRow {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        kind: r.get(2)?,
                        description: r.get(3)?,
                        builtin: r.get(4)?,
                        summary: crate::summary::summary(&doc),
                    };
                    Ok((row, doc))
                },
            )
            .optional()?
            .ok_or_else(|| DbError::UnknownTemplate(id.into()))?;
        Ok((row.0, brew_store::from_str(&row.1)?))
    }

    pub(crate) fn put_template(
        &self,
        id: &str,
        name: &str,
        kind: &str,
        description: &str,
        builtin: bool,
        project: &Project,
    ) -> Result<(), DbError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO templates (id, name, kind, description, builtin, document)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id,
                name,
                kind,
                description,
                builtin,
                brew_store::to_string(project)?
            ],
        )?;
        Ok(())
    }

    /// «Guardar como plantilla»: sin lotes de producción, existencias ni bitácora, y con los
    /// equipos apagados; se queda el diseño, el catálogo, el almacén y los usuarios.
    pub fn save_as_template(
        &self,
        project: &Project,
        name: &str,
        kind: &str,
        description: &str,
    ) -> Result<String, DbError> {
        let mut clean = project.clone();
        clean.name = name.into();
        clean.batches.clear();
        // El mismo catálogo (materiales, proveedores, clases y almacenes), sin existencias.
        clean.inventory = clean.inventory.catalog_only();
        for e in &mut clean.equipment {
            e.state = Default::default();
        }
        let id = self.free_id("templates", name)?;
        self.put_template(&id, name, kind, description, false, &clean)?;
        Ok(id)
    }

    /// Un id legible y libre en `table`, a partir del nombre: «Mi planta» → `mi-planta`, `mi-planta-2`…
    pub(crate) fn free_id(&self, table: &str, name: &str) -> Result<String, DbError> {
        let slug: String = name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        let slug = if slug.is_empty() {
            "proyecto".into()
        } else {
            slug
        };
        let taken = |id: &str| -> Result<bool, DbError> {
            let sql = format!("SELECT 1 FROM {table} WHERE id = ?1");
            Ok(self
                .conn
                .query_row(&sql, [id], |_| Ok(()))
                .optional()?
                .is_some())
        };
        let mut id = slug.clone();
        let mut n = 2;
        while taken(&id)? {
            id = format!("{slug}-{n}");
            n += 1;
        }
        Ok(id)
    }
}
