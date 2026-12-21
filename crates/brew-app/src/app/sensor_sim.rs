//! Campos de «Simulación del instrumento» en la pestaña «Sensor <tag>»: se llenan al abrirla y
//! «Aplicar simulación» los manda como `EditCommand::SetSensor` (se deshace y queda en la
//! bitácora; el dominio rechaza en modo real).

use brew_core::console::{parse_profile, profile_text};
use brew_core::{EditCommand, Sensor};
use gpui::Context;

use super::PlantWindow;
use super::store_form::number;

pub const SIM_PROFILE: &str = "sim-perfil";
pub const SIM_FORCED: &str = "sim-forzado";
pub const SIM_NOISE: &str = "sim-ruido";
pub const SIM_DRIFT: &str = "sim-deriva";
pub const SIM_PERIOD: &str = "sim-periodo";
pub const SIM_LATENCY: &str = "sim-latencia";
pub const SIM_JITTER: &str = "sim-jitter";
pub const SIM_LOSS: &str = "sim-perdida";
pub const SIM_SPIKE_P: &str = "sim-pico-prob";
pub const SIM_SPIKE_SIZE: &str = "sim-pico-tam";

pub fn sim_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        (SIM_PROFILE, "vacío: lee la planta · seno 60 5 600"),
        (SIM_FORCED, "vacío: sin forzar"),
        (SIM_NOISE, "σ del ruido"),
        (SIM_DRIFT, "por hora de uso"),
        (SIM_PERIOD, "una lectura cada"),
        (SIM_LATENCY, "0: sin red"),
        (SIM_JITTER, "± uniforme"),
        (SIM_LOSS, "0 a 1"),
        (SIM_SPIKE_P, "por muestra, 0 a 1"),
        (SIM_SPIKE_SIZE, "fracción del rango"),
    ]
    .into_iter()
}

fn values(s: &Sensor) -> [(&'static str, String); 10] {
    let n = |v: f64| format!("{v}");
    [
        (SIM_PROFILE, profile_text(s.sim.profile)),
        (SIM_FORCED, s.sim.forced.map(n).unwrap_or_default()),
        (SIM_NOISE, n(s.noise)),
        (SIM_DRIFT, n(s.sim.drift_per_h)),
        (SIM_PERIOD, n(s.period_s)),
        (SIM_LATENCY, n(s.sim.latency_ms)),
        (SIM_JITTER, n(s.sim.jitter_ms)),
        (SIM_LOSS, n(s.sim.loss)),
        (SIM_SPIKE_P, n(s.sim.spike_chance)),
        (SIM_SPIKE_SIZE, n(s.sim.spike_size)),
    ]
}

impl PlantWindow {
    pub(super) fn load_sensor_sim(&mut self, s: &Sensor, cx: &mut Context<Self>) {
        for (key, value) in values(s) {
            if let Some(f) = self.form.field(key) {
                f.update(cx, |f, cx| f.set_text(value, cx));
            }
        }
    }

    pub fn apply_sensor_sim(&mut self, cx: &mut Context<Self>) {
        let Some(mut s) = self.form.rules.view.as_ref().and_then(|id| {
            self.plant
                .as_ref()
                .ok()
                .and_then(|p| p.project.sensor(id).cloned())
        }) else {
            return;
        };
        let profile = match parse_profile(&self.form.text(SIM_PROFILE, cx)) {
            Ok(p) => p,
            Err(e) => {
                self.status = Some(format!("Perfil: {e}"));
                return;
            }
        };
        let forced = self.form.text(SIM_FORCED, cx);
        let n = |w: &Self, key| number(&w.form.text(key, cx));
        s.sim.profile = profile;
        s.sim.forced = (!forced.trim().is_empty()).then(|| number(&forced));
        s.noise = n(self, SIM_NOISE);
        s.sim.drift_per_h = n(self, SIM_DRIFT);
        s.period_s = n(self, SIM_PERIOD);
        s.sim.latency_ms = n(self, SIM_LATENCY);
        s.sim.jitter_ms = n(self, SIM_JITTER);
        s.sim.loss = n(self, SIM_LOSS);
        s.sim.spike_chance = n(self, SIM_SPIKE_P);
        s.sim.spike_size = n(self, SIM_SPIKE_SIZE);
        self.edit(EditCommand::SetSensor {
            sensor: Box::new(s),
        });
        if self.status.is_none() {
            self.status = Some("Simulación del sensor aplicada (se puede deshacer)".into());
        }
    }
}
