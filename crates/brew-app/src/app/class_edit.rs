//! Pestaña «Clases de material»: borrador de la clase elegida (`EditCommand::SetMaterialClass`,
//! con deshacer) y la clase de cada material (`AssignMaterialClass`).

use brew_core::materials::{MaterialClass, MaterialKind, MaterialUnit};
use brew_core::{EditCommand, ElementId};
use gpui::Context;

use super::PlantWindow;
use super::store_form::{Sheet, number};

pub const MC_CODE: &str = "clase-codigo";
pub const MC_NAME: &str = "clase-nombre";
pub const MC_MIN: &str = "clase-min";
pub const MC_MAX: &str = "clase-max";
pub const MC_STORAGE: &str = "clase-condiciones";

pub fn class_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        (MC_CODE, "MAL"),
        (MC_NAME, "Malta"),
        (MC_MIN, "Sin mínimo"),
        (MC_MAX, "Sin máximo"),
        (MC_STORAGE, "Seco, lejos de la luz"),
    ]
    .into_iter()
}

#[derive(Default)]
pub struct ClassForm {
    pub draft: Option<MaterialClass>,
}

fn optional(text: &str) -> Option<f64> {
    (!text.trim().is_empty()).then(|| number(text))
}

impl PlantWindow {
    pub fn open_classes(&mut self, cx: &mut Context<Self>) {
        let first = self
            .plant
            .as_ref()
            .ok()
            .and_then(|p| p.project.inventory.classes.first().map(|c| c.id.clone()));
        self.pick_class(first, cx);
        self.open_sheet(Sheet::MaterialClasses);
    }

    /// `None`: una clase nueva.
    pub fn pick_class(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        let Ok(plant) = self.plant.as_ref() else {
            return;
        };
        let inv = &plant.project.inventory;
        let draft = match id.and_then(|id| inv.class(&id)) {
            Some(c) => c.clone(),
            None => {
                let mut c = MaterialClass::base(MaterialKind::Malt, MaterialUnit::Kilogram);
                let n = inv.classes.len() + 1;
                c.id = ElementId::new(format!("mc-{n:02}"));
                c.code = format!("C{n:02}");
                c.name = "Clase nueva".into();
                c
            }
        };
        let text = |v: Option<f64>| v.map_or(String::new(), |x| format!("{x}"));
        for (key, value) in [
            (MC_CODE, draft.code.clone()),
            (MC_NAME, draft.name.clone()),
            (MC_MIN, text(draft.min_c)),
            (MC_MAX, text(draft.max_c)),
            (MC_STORAGE, draft.storage.clone()),
        ] {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(value, cx));
            }
        }
        self.form.class = ClassForm { draft: Some(draft) };
    }

    pub fn change_class_draft(&mut self, f: impl FnOnce(&mut MaterialClass)) {
        if let Some(c) = self.form.class.draft.as_mut() {
            f(c);
        }
    }

    pub fn save_material_class(&mut self, cx: &mut Context<Self>) {
        let f = &self.form;
        let (code, name) = (f.text(MC_CODE, cx), f.text(MC_NAME, cx));
        let (min, max, storage) = (
            f.text(MC_MIN, cx),
            f.text(MC_MAX, cx),
            f.text(MC_STORAGE, cx),
        );
        let Some(mut c) = self.form.class.draft.clone() else {
            return;
        };
        c.code = code;
        c.name = name;
        c.min_c = optional(&min);
        c.max_c = optional(&max);
        c.storage = storage;
        self.form.class.draft = Some(c.clone());
        self.edit(EditCommand::SetMaterialClass { class: Box::new(c) });
        if self.status.is_none() {
            self.status = Some("Clase guardada (se puede deshacer)".into());
        }
    }

    pub fn remove_material_class(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.form.class.draft.as_ref().map(|c| c.id.clone()) else {
            return;
        };
        self.edit(EditCommand::RemoveMaterialClass { class_id: id });
        if self.status.is_none() {
            self.pick_class(None, cx);
        }
    }

    pub fn assign_class(&mut self, material: ElementId, class: Option<ElementId>) {
        self.edit(EditCommand::AssignMaterialClass {
            material_id: material,
            class_id: class,
        });
    }
}
