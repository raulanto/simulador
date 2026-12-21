//! Reglas del almacén que dependen del material: las de su clase, si tiene, y si no las del
//! proyecto.

use super::Project;
use crate::id::ElementId;
use crate::settings::PickPolicy;

impl Project {
    /// Política de salida: la de la clase del material o la del proyecto.
    pub fn pick_policy(&self, material: &ElementId) -> PickPolicy {
        self.inventory
            .class_of(material)
            .and_then(|c| c.policy)
            .unwrap_or(self.settings.store.policy)
    }

    /// Si un lote nuevo entra en cuarentena hasta inspeccionarlo: lo pide el proyecto o la
    /// clase del material.
    pub fn inspection_required(&self, material: &ElementId) -> bool {
        self.settings.store.inspection_required
            || self
                .inventory
                .class_of(material)
                .is_some_and(|c| c.inspection)
    }
}
