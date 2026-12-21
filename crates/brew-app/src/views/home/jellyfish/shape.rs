//! Forma y nado de una medusa: campana que late, brazos orales y tentáculos que fluyen.

use std::f32::consts::FRAC_PI_2;

/// Celda de la rejilla en px: el texto se escala para que cada carácter mida justo esto.
pub(super) const CELL_X: f32 = 8.0;
pub(super) const CELL_Y: f32 = 12.0;
/// Posición de cada medusa (fracción del ancho y del recorrido), tamaño, latidos por segundo y
/// cercanía (0 lejana, chica y tenue; 1 cercana y brillante).
const SPECS: [(f32, f32, f32, f32, f32); 5] = [
    (0.15, 0.12, 250.0, 0.34, 0.35),
    (0.55, 0.62, 380.0, 0.26, 1.0),
    (0.85, 0.30, 300.0, 0.30, 0.7),
    (0.72, 0.95, 220.0, 0.38, 0.5),
    (0.34, 0.40, 170.0, 0.42, 0.2),
];
const ARMS: [(f32, f32); 4] = [(-0.3, 1.25), (-0.1, 1.6), (0.12, 1.45), (0.3, 1.15)];
const TENTACLES: usize = 9;
/// Largo máximo de lo que cuelga, en radios de la campana.
const TAIL: f32 = 3.6;

#[derive(Clone, Copy)]
pub(super) struct Jelly {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub angle: f32,
    pub cycle: f32,
    pub time: f32,
    pub phase: f32,
    pub near: f32,
}

/// Contracción en un latido: rápida al empujar y lenta al relajarse (0 suelta, 1 cerrada).
pub(super) fn squeeze(cycle: f32) -> f32 {
    let s = cycle.rem_euclid(1.0);
    if s < 0.28 {
        (s / 0.28 * FRAC_PI_2).sin()
    } else {
        ((s - 0.28) / 0.72 * FRAC_PI_2).cos()
    }
}

/// Avance acumulado: cada latido empuja con más fuerza al cuarto del ciclo y luego planea.
fn stroke(cycle: f32) -> f32 {
    let rest = 1.0 - cycle.rem_euclid(1.0);
    cycle.floor() + 1.0 - 5.0 * rest.powi(4) + 4.0 * rest.powi(5)
}

/// Coloca la medusa `i`: sube a impulsos, se inclina hacia donde deriva y vuelve a entrar por abajo.
pub(super) fn place(i: usize, width: f32, height: f32, time: f32, scale: f32) -> Jelly {
    let (fx, fy, size, beat, near) = SPECS[i];
    let seed = i as f32 * 1.73;
    let radius = size * scale * 0.5;
    let cycle = time * beat + seed;
    let drift = time * 0.06 + seed;
    let span = height + radius * (1.0 + TAIL + 2.0);
    let travel = stroke(cycle) * radius * 0.42;
    Jelly {
        x: width * fx - drift.cos() * radius * 1.2,
        y: height + radius - (fy * span + travel).rem_euclid(span),
        radius,
        angle: drift.sin() * 0.32,
        cycle,
        time,
        phase: seed,
        near,
    }
}

pub(super) fn count() -> usize {
    SPECS.len()
}

impl Jelly {
    pub(super) fn reach(&self) -> f32 {
        self.radius * (1.0 + TAIL + 0.3)
    }

    /// Centro de la campana en pantalla, para el brillo.
    pub(super) fn bell_center(&self) -> (f32, f32) {
        let h = self.radius * 0.39;
        (self.x - self.angle.sin() * h, self.y + self.angle.cos() * h)
    }

    /// Cuánto se ve la medusa en el punto (x, y), de 0 a 1.
    pub(super) fn intensity(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = (x - self.x, y - self.y);
        let reach = self.reach();
        if dx * dx + dy * dy > reach * reach {
            return 0.0;
        }
        let (sin, cos) = self.angle.sin_cos();
        // u baja por el eje desde la cúpula; v es lateral.
        let u = -dx * sin + dy * cos;
        let v = dx * cos + dy * sin;
        let q = squeeze(self.cycle);
        let height = self.radius * 0.78 * (1.0 + 0.14 * q);
        let half = self.radius * (1.0 - 0.2 * q);

        let bell = self.bell(u, v, height, half, q);
        if bell > 0.0 {
            return bell;
        }
        self.arms(u, v, height, half)
            .max(self.tentacles(u, v, height, half))
    }

    fn bell(&self, u: f32, v: f32, height: f32, half: f32, q: f32) -> f32 {
        let rim = height + (v / half * 15.7 + self.phase).sin() * CELL_Y * 0.3;
        if u < 0.0 || u > rim {
            return 0.0;
        }
        let depth = (u / height).min(1.0);
        let wide = half * (1.0 - (1.0 - depth).powi(2)).sqrt();
        let edge = 1.0 - v.abs() / wide.max(1.0);
        if edge <= 0.0 {
            return 0.0;
        }
        let shell = (1.0 - edge).powi(2);
        let ribs = (v.atan2(u + height * 0.35) * 10.0 + self.time * 0.3).cos() * 0.5 + 0.5;
        let cavity = ((depth - 0.55) / 0.45).clamp(0.0, 1.0) * edge.min(1.0) * 0.3;
        (0.42 + shell * 0.3 + ribs * 0.12 + (1.0 - depth) * 0.16 + q * 0.08 - cavity)
            .clamp(0.0, 1.0)
    }

    /// Brazos orales: cintas anchas y festoneadas que cuelgan del centro.
    fn arms(&self, u: f32, v: f32, height: f32, half: f32) -> f32 {
        let r = self.radius;
        let mut best: f32 = 0.0;
        for (j, (at, length)) in ARMS.iter().enumerate() {
            let tail = u - height * 0.6;
            let length = r * length;
            if tail < 0.0 || tail > length {
                continue;
            }
            let p = tail / length;
            let j = j as f32;
            let sway = (p * 3.4 - self.time * 0.9 + j * 1.3).sin() * (r * 0.08 + p * r * 0.22);
            let center = at * half + sway - self.angle * tail * 0.4;
            let frill = 0.8 + 0.2 * (p * 14.0 - self.time * 2.0 + j).sin();
            let wide = r * (0.16 - p * 0.11) * frill + CELL_X * 0.4;
            let fill = 1.0 - (v - center).abs() / wide;
            if fill > 0.0 {
                best = best.max((0.38 + fill * 0.42) * (1.0 - p * 0.4));
            }
        }
        best
    }

    /// Tentáculos del borde: hilos largos de cuentas que se cierran con retraso tras cada latido.
    fn tentacles(&self, u: f32, v: f32, height: f32, half: f32) -> f32 {
        let tail = u - height;
        if tail < 0.0 {
            return 0.0;
        }
        let mut best: f32 = 0.0;
        for k in 0..TENTACLES {
            let length = self.radius * (2.0 + ((k * 7) % 5) as f32 * 0.4);
            if tail > length {
                continue;
            }
            let p = tail / length;
            let kf = k as f32;
            let lagged = squeeze(self.cycle - p * 0.35);
            let root = (kf / (TENTACLES - 1) as f32 - 0.5) * 2.0 * half * 0.92;
            let wave =
                (p * 6.0 - self.time * 1.6 + kf * 0.9).sin() * (2.0 + p * self.radius * 0.28);
            let center =
                root * (1.0 - 0.25 * lagged) * (1.0 - 0.25 * p) + wave - self.angle * tail * 0.5;
            let filament = 1.0 - (v - center).abs() / (1.2 + CELL_X * 0.6);
            if filament > 0.0 {
                let bead = 0.75 + 0.25 * (tail * 0.35 - self.time * 3.0 + kf).sin();
                best = best.max((0.26 + filament * 0.32) * bead * (1.0 - p * 0.55));
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jelly() -> Jelly {
        Jelly {
            x: 200.0,
            y: 100.0,
            radius: 60.0,
            angle: 0.0,
            cycle: 0.0,
            time: 0.0,
            phase: 0.0,
            near: 1.0,
        }
    }

    #[test]
    fn bell_is_a_dome_that_widens_to_its_rim() {
        let jelly = jelly();
        assert_eq!(jelly.intensity(jelly.x + 48.0, jelly.y + 8.0), 0.0);
        assert!(jelly.intensity(jelly.x + 48.0, jelly.y + 40.0) > 0.0);
        assert!(jelly.intensity(jelly.x, jelly.y + 10.0) > 0.4);
    }

    #[test]
    fn nothing_is_drawn_far_from_the_jelly() {
        let jelly = jelly();
        assert_eq!(jelly.intensity(jelly.x + jelly.reach() + 1.0, jelly.y), 0.0);
        assert_eq!(jelly.intensity(jelly.x, jelly.y - 5.0), 0.0);
    }

    #[test]
    fn beat_squeezes_fast_and_pushes_forward() {
        assert_eq!(squeeze(0.0), 0.0);
        assert!((squeeze(0.28) - 1.0).abs() < 1e-4);
        assert!(squeeze(0.9) < 0.3);
        assert_eq!(stroke(0.0), 0.0);
        assert!((stroke(1.0) - 1.0).abs() < 1e-4);
        // empuja más en el primer medio latido que en el segundo
        assert!(stroke(0.5) > 0.7);
    }

    #[test]
    fn placed_jellies_rise_over_time() {
        let early = place(1, 1280.0, 800.0, 10.0, 1.0);
        let later = place(1, 1280.0, 800.0, 14.0, 1.0);
        assert!(later.y < early.y || later.y > 700.0); // sube, o volvió a entrar por abajo
    }
}
