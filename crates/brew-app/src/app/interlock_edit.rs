//! Pestaña de un interbloqueo: el borrador (`RulesForm::interlock`) guarda lo que se elige en
//! menús; descripción, retardo, valores de las condiciones y el puenteo son campos de texto.
//! Guardar manda `SetInterlock`; rearmar y puentear son órdenes de operación
//! (`InterlockCommand`), con su permiso en el dominio.

use brew_core::condition::Condition;
use brew_core::{
    Command, EditCommand, ElementId, EquipmentState, Interlock, InterlockCommand, Plant,
};
use gpui::{App, Context};

use super::PlantWindow;
use super::store_form::{Sheet, number};

pub const MAX_CONDITIONS: usize = 8;
pub const CONDITION_KEYS: [&str; MAX_CONDITIONS] = [
    "il-c0", "il-c1", "il-c2", "il-c3", "il-c4", "il-c5", "il-c6", "il-c7",
];
pub const DESCRIPTION: &str = "il-descripcion";
pub const DELAY: &str = "il-retardo";
pub const BYPASS_REASON: &str = "il-puenteo-motivo";
pub const BYPASS_MIN: &str = "il-puenteo-min";

pub fn interlock_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        (
            DESCRIPTION,
            "Qué protege, por ejemplo «nivel mínimo antes de calentar»",
        ),
        (DELAY, "Segundos incumplido antes de disparar"),
        (BYPASS_REASON, "Por qué se puentea (obligatorio)"),
        (BYPASS_MIN, "Minutos, hasta 480"),
    ]
    .into_iter()
    .chain(CONDITION_KEYS.iter().map(|k| (*k, "Valor")))
}

/// Valor de una condición de sensor en la unidad de visualización.
fn shown(plant: &Plant, c: &Condition) -> Option<f64> {
    let s = plant.project.sensor(c.sensor()?)?;
    Some(plant.shown(s, c.value()?))
}

fn with_value(c: &Condition, value: f64) -> Condition {
    match c {
        Condition::SensorAtLeast { sensor_id, .. } => Condition::SensorAtLeast {
            sensor_id: sensor_id.clone(),
            value,
        },
        Condition::SensorAtMost { sensor_id, .. } => Condition::SensorAtMost {
            sensor_id: sensor_id.clone(),
            value,
        },
        other => other.clone(),
    }
}

impl PlantWindow {
    pub(crate) fn set_text(&self, key: &str, value: String, cx: &mut Context<Self>) {
        if let Some(f) = self.form.field(key) {
            f.update(cx, |f, cx| f.set_text(value, cx));
        }
    }

    fn fill_conditions(&self, cx: &mut Context<Self>) {
        let (Ok(plant), Some(il)) = (&self.plant, &self.form.rules.interlock) else {
            return;
        };
        for (i, key) in CONDITION_KEYS.iter().enumerate() {
            let text = il
                .conditions
                .get(i)
                .and_then(|c| shown(plant, c))
                .map_or(String::new(), |v| format!("{v:.3}"));
            self.set_text(key, text, cx);
        }
    }

    /// Abre el interbloqueo `id`, o uno nuevo para el equipo elegido.
    pub fn open_interlock(&mut self, id: Option<ElementId>, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let p = &plant.project;
        let il = id
            .and_then(|id| p.interlocks.iter().find(|i| i.id == id).cloned())
            .unwrap_or_else(|| Interlock {
                equipment_id: self
                    .selected
                    .clone()
                    .or_else(|| p.equipment.first().map(|e| e.id.clone()))
                    .unwrap_or_default(),
                ..Default::default()
            });
        self.set_text(DESCRIPTION, il.description.clone(), cx);
        self.set_text(DELAY, format!("{}", il.delay_s), cx);
        self.set_text(BYPASS_REASON, String::new(), cx);
        self.set_text(BYPASS_MIN, "30".into(), cx);
        self.form.rules.interlock = Some(il);
        self.fill_conditions(cx);
        self.open_sheet(Sheet::Interlock);
    }

    /// El interbloqueo como quedaría, con lo escrito pasado a SI.
    pub fn interlock_draft(&self, cx: &App) -> Option<Interlock> {
        let plant = self.plant.as_ref().ok()?;
        let mut il = self.form.rules.interlock.clone()?;
        il.description = self.form.text(DESCRIPTION, cx);
        il.delay_s = number(&self.form.text(DELAY, cx));
        for (c, key) in il.conditions.iter_mut().zip(CONDITION_KEYS) {
            if let Some(s) = c.sensor().and_then(|id| plant.project.sensor(id)) {
                let v = plant.captured(s, number(&self.form.text(key, cx)));
                *c = with_value(c, v);
            }
        }
        Some(il)
    }

    /// Cambia el borrador sin perder lo escrito: primero pasa el texto al borrador.
    pub fn change_interlock(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Interlock)) {
        let Some(mut il) = self.interlock_draft(cx) else {
            return;
        };
        f(&mut il);
        il.conditions.truncate(MAX_CONDITIONS);
        self.form.rules.interlock = Some(il);
        self.fill_conditions(cx);
    }

    /// Condición nueva: el primer sensor del equipo protegido (o del proyecto) debe estar
    /// por debajo del máximo de su rango.
    pub fn add_condition(&mut self, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let p = &plant.project;
        let on = self.form.rules.interlock.as_ref().map(|i| &i.equipment_id);
        let c = p
            .sensors
            .iter()
            .find(|s| Some(&s.equipment_id) == on)
            .or(p.sensors.first())
            .map(|s| Condition::SensorAtMost {
                sensor_id: s.id.clone(),
                value: s.range.max,
            })
            .or_else(|| {
                p.equipment.first().map(|e| Condition::EquipmentIs {
                    equipment_id: e.id.clone(),
                    state: EquipmentState::Off,
                })
            });
        if let Some(c) = c {
            self.change_interlock(cx, |il| il.conditions.push(c));
        }
    }

    pub fn save_interlock(&mut self, cx: &mut Context<Self>) {
        let Some(il) = self.interlock_draft(cx) else {
            return;
        };
        self.edit(EditCommand::SetInterlock {
            interlock: Box::new(il),
        });
        if self.status.is_none() {
            self.close_sheet(Sheet::Interlock);
        }
    }

    fn saved_interlock(&self) -> Option<ElementId> {
        let id = self.form.rules.interlock.as_ref()?.id.clone();
        let plant = self.plant.as_ref().ok()?;
        plant
            .project
            .interlocks
            .iter()
            .any(|i| i.id == id)
            .then_some(id)
    }

    pub fn remove_interlock(&mut self, _: &mut Context<Self>) {
        let Some(interlock_id) = self.saved_interlock() else {
            return;
        };
        self.edit(EditCommand::RemoveInterlock { interlock_id });
        if self.status.is_none() {
            self.close_sheet(Sheet::Interlock);
        }
    }

    pub fn interlock_command(&mut self, command: InterlockCommand) {
        self.run(Command::Interlock(command));
    }

    pub fn reset_interlock(&mut self, _: &mut Context<Self>) {
        if let Some(interlock_id) = self.saved_interlock() {
            self.interlock_command(InterlockCommand::Reset { interlock_id });
        }
    }

    pub fn bypass_interlock(&mut self, cx: &mut Context<Self>) {
        let Some(interlock_id) = self.saved_interlock() else {
            return;
        };
        let reason = self.form.text(BYPASS_REASON, cx);
        let duration_s = number(&self.form.text(BYPASS_MIN, cx)) * 60.0;
        self.interlock_command(InterlockCommand::Bypass {
            interlock_id,
            reason,
            duration_s,
        });
    }

    pub fn end_bypass(&mut self, _: &mut Context<Self>) {
        if let Some(interlock_id) = self.saved_interlock() {
            self.interlock_command(InterlockCommand::EndBypass { interlock_id });
        }
    }
}
