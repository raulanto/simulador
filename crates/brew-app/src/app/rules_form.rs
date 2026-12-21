//! Estado de las pestañas de reglas e instrumentos: alarmas de un sensor, un interbloqueo y la
//! vista del sensor (con su calibración), más los filtros de la sección «Interbloqueos» y el
//! sensor que se monta en una tubería.

use brew_core::{Alarm, Command, EditCommand, ElementId, Interlock};
use gpui::Context;

use super::PlantWindow;
use super::store_form::{Sheet, number};

pub const CAL_OFFSET: &str = "cal-offset";
pub const CAL_GAIN: &str = "cal-ganancia";
pub const PIPE_AT: &str = "tub-posicion";

pub fn rules_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        (CAL_OFFSET, "Offset nuevo, en la unidad SI del sensor"),
        (CAL_GAIN, "Ganancia nueva, por ejemplo 1.000"),
        (PIPE_AT, "Posición en la tubería, 0 a 100 %"),
    ]
    .into_iter()
    .chain(super::alarm_edit::alarm_fields())
    .chain(super::interlock_edit::interlock_fields())
    .chain(super::sensor_sim::sim_fields())
}

/// Filtro de estado de la lista de interbloqueos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StateFilter {
    #[default]
    All,
    Ok,
    Tripped,
    Bypassed,
}

impl StateFilter {
    pub const ALL: [Self; 4] = [Self::All, Self::Ok, Self::Tripped, Self::Bypassed];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Todos",
            Self::Ok => "OK",
            Self::Tripped => "Disparados",
            Self::Bypassed => "Puenteados",
        }
    }
}

#[derive(Default)]
pub struct RulesForm {
    /// Sensor de la pestaña «Alarmas de <tag>» y sus alarmas en edición.
    pub sensor: Option<ElementId>,
    pub alarms: Vec<Alarm>,
    /// Interbloqueo en edición (id vacío: uno nuevo).
    pub interlock: Option<Interlock>,
    /// Sensor de la pestaña «Sensor <tag>».
    pub view: Option<ElementId>,
    /// Filtros de la sección «Interbloqueos».
    pub equipment: Option<ElementId>,
    pub state: StateFilter,
    /// Instrumento elegido para montar en la tubería del inspector.
    pub pipe_mount: Option<ElementId>,
}

impl PlantWindow {
    /// Abre «Sensor <tag>» con su offset y ganancia actuales para calibrar.
    pub fn open_sensor(&mut self, sensor: ElementId, cx: &mut Context<Self>) {
        let Some(s) = self
            .plant
            .as_ref()
            .ok()
            .and_then(|p| p.project.sensor(&sensor))
        else {
            return;
        };
        let (offset, gain) = (s.offset, s.gain);
        let s = s.clone();
        self.load_sensor_sim(&s, cx);
        for (key, value) in [(CAL_OFFSET, offset), (CAL_GAIN, gain)] {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(format!("{value}"), cx));
            }
        }
        self.form.rules.view = Some(sensor.clone());
        self.show_trend(sensor);
        self.open_sheet(Sheet::Sensor);
    }

    pub fn calibrate(&mut self, cx: &mut Context<Self>) {
        let Some(sensor_id) = self.form.rules.view.clone() else {
            return;
        };
        let offset = number(&self.form.text(CAL_OFFSET, cx));
        let gain = number(&self.form.text(CAL_GAIN, cx));
        self.run(Command::Calibrate {
            sensor_id,
            offset,
            gain,
        });
        if self.status.is_none() {
            self.status = Some("Calibración registrada en la bitácora del sensor".into());
        }
    }

    /// Monta el instrumento elegido en la tubería, a la posición escrita (50 % si está vacía).
    pub fn mount_on_pipe(&mut self, connection_id: ElementId, cx: &mut Context<Self>) {
        let Some(instrument_id) = self.form.rules.pipe_mount.clone() else {
            self.status = Some("Elige qué instrumento montar.".into());
            return;
        };
        let text = self.form.text(PIPE_AT, cx);
        let at_pct = if text.is_empty() { 50.0 } else { number(&text) };
        self.edit(EditCommand::AddSensorOnPipe {
            instrument_id,
            connection_id,
            at_pct,
        });
    }
}
