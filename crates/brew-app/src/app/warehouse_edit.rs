//! Pestaña «Almacenes y ubicaciones»: borrador del almacén elegido con sus ubicaciones; se
//! guarda entero (`EditCommand::SetWarehouse`, con deshacer). También el traspaso de un lote.

use brew_core::materials::InventoryCommand;
use brew_core::materials::{Location, Warehouse};
use brew_core::{Command, EditCommand, ElementId};
use gpui::Context;

use super::PlantWindow;
use super::store_form::{Sheet, number};

pub const WH_CODE: &str = "alm-codigo";
pub const WH_NAME: &str = "alm-nombre";
pub const LOC_CODE: &str = "ub-codigo";
pub const LOC_NAME: &str = "ub-nombre";
pub const LOC_CAP: &str = "ub-capacidad";
pub const LOC_MIN: &str = "ub-min";
pub const LOC_MAX: &str = "ub-max";

pub fn warehouse_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        (WH_CODE, "AP"),
        (WH_NAME, "Almacén principal"),
        (LOC_CODE, "A-01-03"),
        (LOC_NAME, "Estante 1, posición 3"),
        (LOC_CAP, "Sin límite"),
        (LOC_MIN, "Sin mínimo"),
        (LOC_MAX, "Sin máximo"),
    ]
    .into_iter()
}

#[derive(Default)]
pub struct WarehouseForm {
    pub draft: Option<Warehouse>,
    /// Ubicación elegida en `draft.locations`.
    pub at: usize,
    /// Destino elegido para traspasar en la pestaña de ajuste.
    pub transfer_to: Option<ElementId>,
}

fn optional(text: &str) -> Option<f64> {
    (!text.trim().is_empty()).then(|| number(text))
}

fn text_of(v: Option<f64>) -> String {
    v.map_or(String::new(), |x| format!("{x}"))
}

impl PlantWindow {
    pub fn open_warehouses(&mut self, cx: &mut Context<Self>) {
        let first = self
            .plant
            .as_ref()
            .ok()
            .and_then(|p| p.project.inventory.warehouses.first().map(|w| w.id.clone()));
        self.pick_warehouse(first, cx);
        self.open_sheet(Sheet::Warehouses);
    }

    /// `None`: un almacén nuevo con una ubicación.
    pub fn pick_warehouse(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        let Ok(plant) = self.plant.as_ref() else {
            return;
        };
        let inv = &plant.project.inventory;
        let draft = match id.and_then(|id| inv.warehouses.iter().find(|w| w.id == id)) {
            Some(w) => w.clone(),
            None => {
                let n = inv.warehouses.len() + 1;
                Warehouse {
                    id: ElementId::new(format!("alm-{n:02}")),
                    code: format!("A{n}"),
                    name: format!("Almacén {n}"),
                    kind: Default::default(),
                    locations: vec![Location {
                        id: ElementId::new(format!("alm-{n:02}-ub-01")),
                        code: format!("A{n}-01"),
                        ..Default::default()
                    }],
                }
            }
        };
        self.form.warehouse = WarehouseForm {
            draft: Some(draft),
            at: 0,
            transfer_to: self.form.warehouse.transfer_to.take(),
        };
        self.load_warehouse(cx);
    }

    fn load_warehouse(&mut self, cx: &mut Context<Self>) {
        let Some(w) = self.form.warehouse.draft.clone() else {
            return;
        };
        let l = w
            .locations
            .get(self.form.warehouse.at)
            .cloned()
            .unwrap_or_default();
        for (key, value) in [
            (WH_CODE, w.code),
            (WH_NAME, w.name),
            (LOC_CODE, l.code),
            (LOC_NAME, l.name),
            (LOC_CAP, text_of(l.capacity)),
            (LOC_MIN, text_of(l.min_c)),
            (LOC_MAX, text_of(l.max_c)),
        ] {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(value, cx));
            }
        }
    }

    /// Pasa lo escrito al borrador.
    fn commit_warehouse(&mut self, cx: &mut Context<Self>) {
        let f = &self.form;
        let (code, name) = (f.text(WH_CODE, cx), f.text(WH_NAME, cx));
        let (lcode, lname) = (f.text(LOC_CODE, cx), f.text(LOC_NAME, cx));
        let (cap, min, max) = (
            f.text(LOC_CAP, cx),
            f.text(LOC_MIN, cx),
            f.text(LOC_MAX, cx),
        );
        let at = self.form.warehouse.at;
        let Some(w) = self.form.warehouse.draft.as_mut() else {
            return;
        };
        w.code = code;
        w.name = name;
        if let Some(l) = w.locations.get_mut(at) {
            l.code = lcode;
            l.name = lname;
            l.capacity = optional(&cap);
            l.min_c = optional(&min);
            l.max_c = optional(&max);
        }
    }

    pub fn change_warehouse(&mut self, f: impl FnOnce(&mut Warehouse, usize)) {
        let at = self.form.warehouse.at;
        if let Some(w) = self.form.warehouse.draft.as_mut() {
            f(w, at);
        }
    }

    pub fn pick_location(&mut self, i: usize, cx: &mut Context<Self>) {
        self.commit_warehouse(cx);
        self.form.warehouse.at = i;
        self.load_warehouse(cx);
    }

    /// Agrega una ubicación dentro de la elegida (`inside`) o al mismo nivel.
    pub fn add_location(&mut self, inside: bool, cx: &mut Context<Self>) {
        self.commit_warehouse(cx);
        let at = self.form.warehouse.at;
        let Some(w) = self.form.warehouse.draft.as_mut() else {
            return;
        };
        let parent = w.locations.get(at).and_then(|l| {
            if inside {
                Some(l.id.clone())
            } else {
                l.parent.clone()
            }
        });
        let n = w.locations.len() + 1;
        w.locations.push(Location {
            id: ElementId::new(format!("{}-ub-{n:02}", w.id)),
            code: format!("{}-{n:02}", w.code),
            parent,
            ..Default::default()
        });
        self.form.warehouse.at = n - 1;
        self.load_warehouse(cx);
    }

    /// Quita la elegida del borrador y suelta a sus hijas; el dominio la protege al guardar.
    pub fn remove_location(&mut self, cx: &mut Context<Self>) {
        let at = self.form.warehouse.at;
        let Some(w) = self.form.warehouse.draft.as_mut() else {
            return;
        };
        if w.locations.len() <= 1 || at >= w.locations.len() {
            return;
        }
        let gone = w.locations.remove(at);
        for l in &mut w.locations {
            if l.parent.as_ref() == Some(&gone.id) {
                l.parent = gone.parent.clone();
            }
        }
        self.form.warehouse.at = 0;
        self.load_warehouse(cx);
    }

    pub fn save_warehouse(&mut self, cx: &mut Context<Self>) {
        self.commit_warehouse(cx);
        let Some(w) = self.form.warehouse.draft.clone() else {
            return;
        };
        self.edit(EditCommand::SetWarehouse {
            warehouse: Box::new(w),
        });
        if self.status.is_none() {
            self.status = Some("Almacén guardado (se puede deshacer)".into());
        }
    }

    pub fn remove_warehouse(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.form.warehouse.draft.as_ref().map(|w| w.id.clone()) else {
            return;
        };
        self.edit(EditCommand::RemoveWarehouse { warehouse_id: id });
        if self.status.is_none() {
            self.pick_warehouse(None, cx);
        }
    }

    /// Traspasa el lote escrito en la pestaña de ajuste a la ubicación elegida.
    pub fn transfer_lot(&mut self, cx: &mut Context<Self>) {
        let Some(to) = self.form.warehouse.transfer_to.clone() else {
            self.status = Some("Elige a qué ubicación va.".into());
            return;
        };
        let f = &self.form;
        let lot_id = ElementId::new(f.text("ajuste-lote", cx).to_uppercase());
        let reason = f.text("ajuste-motivo", cx);
        self.run(Command::Inventory(InventoryCommand::Transfer {
            lot_id,
            to: to.0,
            reason,
        }));
        if self.status.is_none() {
            self.form.clear(&["ajuste-motivo"], cx);
            self.close_sheet(Sheet::Adjust);
        }
    }
}
