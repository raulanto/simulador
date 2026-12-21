//! Pestaña «Alarmas de <tag>»: una tarjeta por límite (HH, H, L, LL) que se activa o se quita.
//! Lo que no es texto (prioridad y modo) vive en el borrador; valor, banda, retardos, motivo,
//! mensaje y acción son campos de texto en la unidad de visualización. Guardar manda
//! `SetAlarms` y el dominio valida (`alarm_check`).

use brew_core::{Alarm, AlarmMode, Command, EditCommand, ElementId, Limit, Sensor};
use gpui::{App, Context};

use super::PlantWindow;
use super::store_form::{Sheet, number};

/// Campo del dominio (`alarm_check`) de cada columna de texto, en orden.
pub const ALARM_FIELDS: [&str; 7] = [
    "valor",
    "banda",
    "activación",
    "desactivación",
    "motivo",
    "mensaje",
    "acción",
];

/// Claves de los campos por límite, en el orden de `Limit::ALL` y de `ALARM_FIELDS`.
pub const ALARM_KEYS: [[&str; 7]; 4] = [
    [
        "al-hh-valor",
        "al-hh-banda",
        "al-hh-on",
        "al-hh-off",
        "al-hh-motivo",
        "al-hh-mensaje",
        "al-hh-accion",
    ],
    [
        "al-h-valor",
        "al-h-banda",
        "al-h-on",
        "al-h-off",
        "al-h-motivo",
        "al-h-mensaje",
        "al-h-accion",
    ],
    [
        "al-l-valor",
        "al-l-banda",
        "al-l-on",
        "al-l-off",
        "al-l-motivo",
        "al-l-mensaje",
        "al-l-accion",
    ],
    [
        "al-ll-valor",
        "al-ll-banda",
        "al-ll-on",
        "al-ll-off",
        "al-ll-motivo",
        "al-ll-mensaje",
        "al-ll-accion",
    ],
];

const HINTS: [&str; 7] = [
    "Límite",
    "Banda muerta",
    "Retardo al activar, s",
    "Retardo al despejar, s",
    "Por qué está suprimida o fuera de servicio",
    "Lo que ve el operador",
    "Qué debe hacer el operador",
];

/// Claves y textos de ayuda para crear los campos al pintar.
pub fn alarm_fields() -> impl Iterator<Item = (&'static str, &'static str)> {
    ALARM_KEYS
        .iter()
        .flat_map(|keys| keys.iter().copied().zip(HINTS))
}

pub fn keys(limit: Limit) -> &'static [&'static str; 7] {
    let at = Limit::ALL.iter().position(|l| *l == limit).unwrap_or(0);
    &ALARM_KEYS[at]
}

/// Valor sugerido al activar un límite: 90, 80, 20 o 10 % del rango.
fn suggested(s: &Sensor, limit: Limit) -> f64 {
    let share = match limit {
        Limit::HighHigh => 0.9,
        Limit::High => 0.8,
        Limit::Low => 0.2,
        Limit::LowLow => 0.1,
    };
    s.range.min + share * (s.range.max - s.range.min)
}

impl PlantWindow {
    fn alarm_sensor(&self) -> Option<&Sensor> {
        let id = self.form.rules.sensor.as_ref()?;
        self.plant.as_ref().ok()?.project.sensor(id)
    }

    fn put_text(&self, key: &str, value: String, cx: &mut Context<Self>) {
        if let Some(f) = self.form.field(key) {
            f.update(cx, |f, cx| f.set_text(value, cx));
        }
    }

    /// Escribe en los campos de `a` sus valores en la unidad de visualización.
    fn fill_alarm(&self, s: &Sensor, a: &Alarm, cx: &mut Context<Self>) {
        let Ok(plant) = &self.plant else { return };
        let shown = plant.shown(s, a.value);
        let band = (plant.shown(s, a.value + a.deadband) - shown).abs();
        let k = keys(a.limit);
        let texts = [
            format!("{shown:.3}"),
            format!("{band:.3}"),
            format!("{}", a.on_delay_s),
            format!("{}", a.off_delay_s),
            a.mode_reason.clone(),
            a.message.clone(),
            a.action.clone(),
        ];
        for (key, text) in k.iter().zip(texts) {
            self.put_text(key, text, cx);
        }
    }

    /// Abre «Alarmas de <tag>» con sus alarmas actuales en el borrador.
    pub fn open_alarms(&mut self, sensor: ElementId, cx: &mut Context<Self>) {
        self.form.rules.sensor = Some(sensor);
        let Some(s) = self.alarm_sensor().cloned() else {
            return;
        };
        for keys in &ALARM_KEYS {
            for k in keys {
                self.put_text(k, String::new(), cx);
            }
        }
        for a in &s.alarms {
            self.fill_alarm(&s, a, cx);
        }
        self.form.rules.alarms = s.alarms.clone();
        self.open_sheet(Sheet::Alarms);
    }

    /// Activa (con valores sugeridos) o quita la alarma de `limit` en el borrador.
    pub fn toggle_alarm(&mut self, limit: Limit, cx: &mut Context<Self>) {
        let Some(s) = self.alarm_sensor().cloned() else {
            return;
        };
        if let Some(at) = self.form.rules.alarms.iter().position(|a| a.limit == limit) {
            self.form.rules.alarms.remove(at);
            return;
        }
        // Banda muerta y retardo: los de la configuración del proyecto (sección Alertas).
        let defaults = self
            .plant
            .as_ref()
            .map(|p| p.project.settings.alerts.clone())
            .unwrap_or_default();
        let a = Alarm {
            limit,
            value: suggested(&s, limit),
            deadband: defaults.hysteresis,
            on_delay_s: defaults.delay_s,
            priority: if matches!(limit, Limit::HighHigh | Limit::LowLow) {
                brew_core::Priority::High
            } else {
                brew_core::Priority::Medium
            },
            ..Default::default()
        };
        self.fill_alarm(&s, &a, cx);
        let order = |l: Limit| Limit::ALL.iter().position(|x| *x == l);
        let alarms = &mut self.form.rules.alarms;
        alarms.push(a);
        alarms.sort_by_key(|a| order(a.limit));
    }

    /// Las alarmas como quedarían: el borrador con lo escrito, pasado a SI.
    pub fn alarms_draft(&self, cx: &App) -> Vec<Alarm> {
        let (Ok(plant), Some(s)) = (&self.plant, self.alarm_sensor()) else {
            return Vec::new();
        };
        let text = |k: &str| self.form.text(k, cx);
        self.form
            .rules
            .alarms
            .iter()
            .map(|a| {
                let k = keys(a.limit);
                let shown = number(&text(k[0]));
                let value = plant.captured(s, shown);
                let band = number(&text(k[1]));
                let deadband = (plant.captured(s, shown + band) - value).abs();
                let before = s.alarms.iter().find(|b| b.limit == a.limit);
                // Quién la sacó de servicio: el de antes si el modo no cambió, si no el de ahora.
                let mode_by = match before {
                    Some(b) if b.mode == a.mode => b.mode_by.clone(),
                    _ if a.mode != AlarmMode::InService => Some(self.user.clone()),
                    _ => None,
                };
                Alarm {
                    value,
                    deadband: if band.is_nan() { f64::NAN } else { deadband },
                    on_delay_s: number(&text(k[2])),
                    off_delay_s: number(&text(k[3])),
                    mode_reason: text(k[4]),
                    mode_by,
                    message: text(k[5]),
                    action: text(k[6]),
                    ..a.clone()
                }
            })
            .collect()
    }

    pub fn save_alarms(&mut self, cx: &mut Context<Self>) {
        let Some(sensor_id) = self.form.rules.sensor.clone() else {
            return;
        };
        let alarms = self.alarms_draft(cx);
        self.edit(EditCommand::SetAlarms { sensor_id, alarms });
        if self.status.is_none() {
            self.close_sheet(Sheet::Alarms);
        }
    }

    /// Cambia el modo de la alarma `index` desde el inspector: «En servicio» se guarda ya; los
    /// otros piden motivo, así que abren el editor con ese modo elegido.
    pub fn set_alarm_mode(
        &mut self,
        sensor: ElementId,
        index: usize,
        mode: AlarmMode,
        cx: &mut Context<Self>,
    ) {
        if mode == AlarmMode::InService {
            let Some(mut alarms) = self
                .plant
                .as_ref()
                .ok()
                .and_then(|p| p.project.sensor(&sensor).map(|s| s.alarms.clone()))
            else {
                return;
            };
            if let Some(a) = alarms.get_mut(index) {
                a.mode = mode;
            }
            self.run(Command::Edit(EditCommand::SetAlarms {
                sensor_id: sensor,
                alarms,
            }));
            return;
        }
        self.open_alarms(sensor, cx);
        if let Some(a) = self.form.rules.alarms.get_mut(index) {
            a.mode = mode;
        }
    }
}
