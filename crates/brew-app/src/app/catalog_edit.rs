//! Editor del catálogo de componentes del proyecto: elegir un tipo llena el formulario y
//! guardar arma `SetComponentType`; la validación (prefijo, tamaño, tipo en uso) es del dominio.

use brew_core::catalog::Design;
use brew_core::{ComponentType, EditCommand, ElementId, EquipmentKind, SizeMm};
use gpui::{App, Context};

use super::PlantWindow;
use super::store_form::{COMPONENT, DESIGN, number};

fn design_texts(d: &Design) -> [String; 14] {
    let n = |v: Option<f64>| v.map(|v| format!("{v}")).unwrap_or_default();
    [
        n(d.nominal_l),
        n(d.design_pressure_pa.map(|p| p / 1000.0)),
        n(d.design_temp_c),
        d.material.clone(),
        d.valve_type.clone(),
        d.actuator.clone(),
        d.dn.map(|v| v.to_string()).unwrap_or_default(),
        n(d.kv),
        n(d.rated_flow_lps),
        n(d.rated_head_m),
        n(d.npsh_required_m),
        n(d.voltage_v),
        d.phases.map(|v| v.to_string()).unwrap_or_default(),
        d.ip.clone(),
    ]
}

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
        let design = ty.as_ref().map(|t| t.design.clone()).unwrap_or_default();
        for ((key, _), value) in DESIGN.iter().zip(design_texts(&design)) {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(value, cx));
            }
        }
        self.form.jacketed = design.jacketed;
        self.form.normally_open = design.normally_open;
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

    /// El tipo tal como está escrito en el formulario, para validarlo mientras se escribe.
    pub fn component_draft(&self, cx: &App) -> Option<ComponentType> {
        let plant = self.plant.as_ref().ok()?;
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
            design: self.read_design(cx),
        };
        Some(ty)
    }

    pub fn save_component(&mut self, cx: &mut Context<Self>) {
        let Some(ty) = self.component_draft(cx) else {
            return;
        };
        let id = ty.id.clone();
        self.status = None;
        self.edit(EditCommand::SetComponentType {
            component: Box::new(ty),
        });
        if self.status.is_none() {
            self.form.component = Some(id);
            self.close_sheet(super::store_form::Sheet::Component);
            self.status = Some("Tipo de catálogo guardado".into());
        }
    }

    /// Los datos de diseño escritos; lo vacío queda sin dato y lo inválido lo rechaza el dominio.
    fn read_design(&self, cx: &App) -> Design {
        let text = |k| self.form.text(k, cx);
        let opt = |k| Some(text(k)).filter(|s| !s.is_empty()).map(|s| number(&s));
        // Un número mal escrito pasa como 0 para que el dominio diga qué campo está mal.
        let int = |k| {
            Some(text(k))
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap_or(0))
        };
        Design {
            nominal_l: opt("dis-volumen"),
            design_pressure_pa: opt("dis-presion").map(|kpa| kpa * 1000.0),
            design_temp_c: opt("dis-temperatura"),
            jacketed: self.form.jacketed,
            material: text("dis-material"),
            valve_type: text("dis-valvula"),
            actuator: text("dis-actuador"),
            normally_open: self.form.normally_open,
            dn: int("dis-dn"),
            kv: opt("dis-kv"),
            rated_flow_lps: opt("dis-caudal"),
            rated_head_m: opt("dis-altura"),
            npsh_required_m: opt("dis-npsh"),
            voltage_v: opt("dis-tension"),
            phases: int("dis-fases").map(|f: u32| u8::try_from(f).unwrap_or(0)),
            ip: text("dis-ip").to_uppercase(),
        }
    }

    /// Abre la pestaña del tipo `id`, o de uno nuevo.
    pub fn open_component(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        self.status = None;
        self.pick_component(id, cx);
        self.open_sheet(super::store_form::Sheet::Component);
    }

    pub fn remove_component(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.form.component.clone() else {
            return;
        };
        self.edit(EditCommand::RemoveComponentType { component_id: id });
        if self.status.is_none() {
            self.close_sheet(super::store_form::Sheet::Component);
            self.pick_component(None, cx);
        }
    }
}
