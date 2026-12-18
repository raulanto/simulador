//! Referencias de la fase 1d: usuarios a roles, lotes a materiales y proveedores, recetas a
//! materiales y equipos, lotes de producción a recetas.

use super::Project;
use crate::error::ProjectError;
use crate::id::ElementId;

impl Project {
    pub(super) fn validate_references(&self) -> Result<(), ProjectError> {
        let missing = |owner: &str, id: &ElementId| ProjectError::UnknownReference {
            owner: owner.into(),
            id: id.clone(),
        };
        for u in &self.users {
            self.role(&u.role)
                .ok_or_else(|| missing(&u.name, &u.role))?;
        }
        let inv = &self.inventory;
        for l in &inv.lots {
            inv.material(&l.material_id)
                .ok_or_else(|| missing(&l.id.0, &l.material_id))?;
            inv.supplier(&l.supplier_id)
                .ok_or_else(|| missing(&l.id.0, &l.supplier_id))?;
        }
        for m in inv.movements() {
            inv.lot(&m.lot_id)
                .ok_or_else(|| missing("movimiento", &m.lot_id))?;
        }
        for r in &self.recipes {
            for line in &r.lines {
                inv.material(&line.material_id)
                    .ok_or_else(|| missing(&r.name, &line.material_id))?;
                if let Some(e) = &line.into {
                    self.equipment(e).ok_or_else(|| missing(&r.name, e))?;
                }
            }
        }
        for b in &self.batches {
            self.recipe(&b.recipe_id)
                .ok_or_else(|| missing(&b.code, &b.recipe_id))?;
        }
        Ok(())
    }
}
