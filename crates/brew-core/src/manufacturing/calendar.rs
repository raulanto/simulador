//! Calendarios de trabajo: días laborables, turnos con horario y capacidad, descansos y días
//! festivos (como los *Schedules* de Arena). Se asignan a equipos, a pasos «Proceso» y a roles
//! de mano de obra; fuera de turno la capacidad es 0.

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

pub const WEEKDAYS: [&str; 7] = [
    "Lunes",
    "Martes",
    "Miércoles",
    "Jueves",
    "Viernes",
    "Sábado",
    "Domingo",
];

/// Un intervalo del día en horas, `start` < 24; si `end` ≤ `start` cruza la medianoche.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Span {
    pub start_h: f64,
    pub end_h: f64,
}

impl Span {
    pub fn hours(&self) -> f64 {
        let d = self.end_h - self.start_h;
        if d > 0.0 { d } else { d + 24.0 }
    }

    pub fn label(&self) -> String {
        format!("{}–{}", clock(self.start_h), clock(self.end_h))
    }

    /// ¿Cae `h` (hora del día) dentro, y empezó hoy (`true`) o ayer (`false`)?
    fn holds(&self, h: f64) -> Option<bool> {
        if self.end_h > self.start_h {
            (h >= self.start_h && h < self.end_h).then_some(true)
        } else if h >= self.start_h {
            Some(true)
        } else {
            (h < self.end_h).then_some(false)
        }
    }
}

/// «06:30».
pub fn clock(h: f64) -> String {
    let m = (h * 60.0).round() as i64;
    format!("{:02}:{:02}", m.div_euclid(60) % 24, m.rem_euclid(60))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shift {
    pub name: String,
    #[serde(flatten)]
    pub span: Span,
    /// Recursos o personas a la vez en este turno.
    #[serde(default = "one")]
    pub capacity: u32,
}

fn one() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Calendar {
    pub id: ElementId,
    pub name: String,
    /// Lunes a domingo.
    pub days: [bool; 7],
    pub shifts: Vec<Shift>,
    /// Descansos dentro de los turnos (comida), todos los días laborables.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub breaks: Vec<Span>,
    /// Días festivos como número de día de la simulación (0 es el primero).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holidays: Vec<u32>,
    /// Equipos y pasos «Proceso» que siguen este calendario.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<ElementId>,
    /// Roles de mano de obra (los de Costos) que trabajan con este calendario.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<String>,
}

impl Calendar {
    /// Lunes a viernes, un turno de 08:00 a 17:00 con comida de 13:00 a 14:00.
    pub fn office(id: ElementId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            days: [true, true, true, true, true, false, false],
            shifts: vec![Shift {
                name: "Matutino".into(),
                span: Span {
                    start_h: 8.0,
                    end_h: 17.0,
                },
                capacity: 1,
            }],
            breaks: vec![Span {
                start_h: 13.0,
                end_h: 14.0,
            }],
            holidays: Vec::new(),
            members: Vec::new(),
            roles: Vec::new(),
        }
    }

    /// Capacidad en el instante `t_s` de la simulación; 0 fuera de turno.
    pub fn capacity_at(&self, clock: &Clock, t_s: f64) -> u32 {
        let (day, h) = clock.at(t_s);
        let works = |d: i64| {
            d >= 0
                && self.days[clock.weekday(d)]
                && !self
                    .holidays
                    .contains(&u32::try_from(d).unwrap_or(u32::MAX))
        };
        if works(day) && self.breaks.iter().any(|b| b.holds(h).is_some()) {
            return 0;
        }
        self.shifts
            .iter()
            .filter(|s| match s.span.holds(h) {
                Some(true) => works(day),
                Some(false) => works(day - 1),
                None => false,
            })
            .map(|s| s.capacity)
            .sum()
    }

    /// Horas en turno entre `from_s` y `to_s` (paso de 5 min).
    pub fn hours_on(&self, clock: &Clock, from_s: f64, to_s: f64) -> f64 {
        const STEP: f64 = 300.0;
        let mut t = from_s;
        let mut on = 0.0;
        while t < to_s {
            let dt = STEP.min(to_s - t);
            if self.capacity_at(clock, t + dt / 2.0) > 0 {
                on += dt;
            }
            t += dt;
        }
        on / 3600.0
    }

    /// Horas de trabajo por semana (sin festivos).
    pub fn weekly_hours(&self) -> f64 {
        let day: f64 = self.shifts.iter().map(|s| s.span.hours()).sum::<f64>()
            - self.breaks.iter().map(Span::hours).sum::<f64>();
        day.max(0.0) * self.days.iter().filter(|d| **d).count() as f64
    }

    pub fn holds(&self, id: &ElementId) -> bool {
        self.members.contains(id)
    }
}

/// Día y hora en que empieza la simulación.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Clock {
    /// 0 es lunes.
    pub start_weekday: u8,
    pub start_hour: f64,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            start_weekday: 0,
            start_hour: 8.0,
        }
    }
}

impl Clock {
    /// Día (desde el primero) y hora del día.
    pub fn at(&self, t_s: f64) -> (i64, f64) {
        let h = self.start_hour + t_s / 3600.0;
        let day = (h / 24.0).floor();
        (day as i64, h - day * 24.0)
    }

    pub fn weekday(&self, day: i64) -> usize {
        (i64::from(self.start_weekday) + day).rem_euclid(7) as usize
    }

    /// «Día 3, miércoles 14:20».
    pub fn label(&self, t_s: f64) -> String {
        let (d, h) = self.at(t_s);
        format!(
            "día {}, {} {}",
            d + 1,
            WEEKDAYS[self.weekday(d)].to_lowercase(),
            clock(h)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shifts_breaks_weekends_and_holidays() {
        let mut c = Calendar::office(ElementId::new("cal"), "Oficina");
        let clock = Clock::default(); // lunes 08:00
        let h = |d: f64, hour: f64| (d * 24.0 + hour - 8.0) * 3600.0;
        assert_eq!(c.capacity_at(&clock, h(0.0, 9.0)), 1);
        assert_eq!(c.capacity_at(&clock, h(0.0, 13.5)), 0, "comida");
        assert_eq!(c.capacity_at(&clock, h(0.0, 18.0)), 0, "noche");
        assert_eq!(c.capacity_at(&clock, h(5.0, 9.0)), 0, "sábado");
        c.holidays.push(1);
        assert_eq!(c.capacity_at(&clock, h(1.0, 9.0)), 0, "festivo");
        assert_eq!(c.weekly_hours(), 40.0);
        assert!((c.hours_on(&clock, 0.0, 86_400.0) - 8.0).abs() < 1e-9);
    }

    #[test]
    fn a_night_shift_crosses_midnight() {
        let mut c = Calendar::office(ElementId::new("cal"), "Noche");
        c.breaks.clear();
        c.days = [true, false, false, false, false, false, false];
        c.shifts[0].span = Span {
            start_h: 22.0,
            end_h: 6.0,
        };
        let clock = Clock {
            start_weekday: 0,
            start_hour: 0.0,
        };
        assert_eq!(c.capacity_at(&clock, 23.0 * 3600.0), 1);
        assert_eq!(
            c.capacity_at(&clock, 27.0 * 3600.0),
            1,
            "martes 03:00 sigue el del lunes"
        );
        assert_eq!(
            c.capacity_at(&clock, 3.0 * 3600.0),
            0,
            "lunes 03:00 sería del domingo"
        );
        assert_eq!(clock.label(27.0 * 3600.0), "día 2, martes 03:00");
    }
}
