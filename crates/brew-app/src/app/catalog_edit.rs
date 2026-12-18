//! Editor del catálogo de componentes del proyecto: elegir un tipo llena el formulario y
//! guardar arma `SetComponentType`; la validación (prefijo, tamaño, tipo en uso) es del dominio.

use brew_core::{ComponentType, EditCommand, ElementId, EquipmentKind, SizeMm};
use gpui::Context;

use super::PlantWindow;
use super::store_form::{COMPONENT, number};

fn ports(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

impl PlantWindow {
    /// Agrega un equipo del tipo `id` en el centro de lo que se ve.
    pub fn add_from_catalog(&mut self, component_id: ElementId) {
        let (w, h) = self.canvas_size.get();
        let position = crate::scale::to_mm(self.viewport.to_canvas((w / 2.0, h / 2.0)));
        self.edit(EditCommand::AddEquipment {
            component_id,
            position,
        });
        if self.status.is_none()
            && let Ok(plant) = &self.plant
        {
            self.selected = plant.project.equipment.last().map(|e| e.id.clone());
        }
    }

    /// Llena el formulario con el tipo `id`, o lo vacía para uno nuevo.
    pub fn pick_component(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        let ty = id.as_ref().and_then(|id| {
            let p = &self.plant.as_ref().ok()?.project;
            p.component(id).cloned()
        });
        let values: [String; 8] = match &ty {
            Some(t) => [
                t.name.clone(),
                t.category.clone(),
                t.prefix.clone(),
                format!("{}", t.size.width),
                format!("{}", t.size.height),
                t.power_w.map(|w| format!("{w}")).unwrap_or_default(),
                t.inputs.join(", "),
                t.outputs.join(", "),
            ],
            None => Default::default(),
        };
        for ((key, _), value) in COMPONENT.iter().zip(values) {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(value, cx));
            }
        }
        self.form.model = ty.as_ref().map(|t| t.model);
        self.form.component = ty.map(|t| t.id);
    }

    /// Lo escrito pasa a ser un tipo nuevo: «(copia)» en el nombre y prefijo por escribir.
    pub fn duplicate_component(&mut self, cx: &mut Context<Self>) {
        let name = self.form.text("tipo-nombre", cx);
        self.form.component = None;
        for (key, value) in [
            ("tipo-nombre", format!("{name} (copia)")),
            ("tipo-prefijo", String::new()),
        ] {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(value, cx));
            }
        }
    }

    pub fn save_component(&mut self, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let text = |k| self.form.text(k, cx);
        let name = text("tipo-nombre");
        let id = self.form.component.clone().unwrap_or_else(|| {
            let base = format!("tipo-{}", name.to_lowercase().replace(' ', "-"));
            let mut id = ElementId::new(base.clone());
            let mut n = 2;
            while plant.project.component(&id).is_some() {
                id = ElementId::new(format!("{base}-{n}"));
                n += 1;
            }
            id
        });
        let power = text("tipo-potencia");
        let ty = ComponentType {
            id: id.clone(),
            name,
            category: text("tipo-categoria"),
            model: self.form.model.unwrap_or(EquipmentKind::Tank),
            prefix: text("tipo-prefijo").to_uppercase(),
            size: SizeMm {
                width: number(&text("tipo-ancho")),
                height: number(&text("tipo-alto")),
            },
            power_w: (!power.is_empty()).then(|| number(&power)),
            inputs: ports(&text("tipo-entradas")),
            outputs: ports(&text("tipo-salidas")),
        };
        self.edit(EditCommand::SetComponentType { component: ty });
        if self.status.is_none() {
            self.form.component = Some(id);
            self.status = Some("Tipo de catálogo guardado".into());
        }
    }

    pub fn remove_component(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.form.component.clone() else {
            return;
        };
        self.edit(EditCommand::RemoveComponentType { component_id: id });
        if self.status.is_none() {
            self.pick_component(None, cx);
        }
    }
}
