//! Fórmulas de hidráulica de una línea, en SI: velocidad, Reynolds, factor de fricción de
//! Swamee-Jain, Darcy-Weisbach con pérdidas menores, volumen, tránsito, golpe de ariete
//! (Joukowsky) y NPSH disponible. El motor y las validaciones de diseño las usan.

pub const G: f64 = 9.806_65;
/// Presión atmosférica, Pa.
pub const P_ATM: f64 = 101_325.0;

/// Datos de una línea para el cálculo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    /// Diámetro interior efectivo, m.
    pub d_m: f64,
    pub length_m: f64,
    /// Rugosidad absoluta, m.
    pub roughness_m: f64,
    /// Suma de K de codos, accesorios y obstrucciones.
    pub k_sum: f64,
    /// Altura del destino menos la del origen, m.
    pub rise_m: f64,
}

/// Fluido de la línea.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fluid {
    /// kg/m³.
    pub density: f64,
    /// Pa·s.
    pub viscosity: f64,
}

pub fn area_m2(d_m: f64) -> f64 {
    std::f64::consts::PI * d_m * d_m / 4.0
}

/// Velocidad media, m/s, para un caudal en L/s.
pub fn velocity(q_lps: f64, d_m: f64) -> f64 {
    if d_m <= 0.0 {
        return 0.0;
    }
    q_lps / 1000.0 / area_m2(d_m)
}

pub fn reynolds(v: f64, d_m: f64, f: Fluid) -> f64 {
    if f.viscosity <= 0.0 {
        return 0.0;
    }
    f.density * v.abs() * d_m / f.viscosity
}

/// Factor de fricción de Darcy: 64/Re en laminar (Re < 2300) y Swamee-Jain en turbulento.
pub fn friction(re: f64, roughness_m: f64, d_m: f64) -> f64 {
    if re <= 0.0 || d_m <= 0.0 {
        return 0.0;
    }
    if re < 2300.0 {
        return 64.0 / re;
    }
    let x = roughness_m / (3.7 * d_m) + 5.74 / re.powf(0.9);
    0.25 / x.log10().powi(2)
}

/// Pérdida de carga de la línea para un caudal, m de columna de fluido, sin la altura.
pub fn head_loss_m(q_lps: f64, line: Line, f: Fluid) -> f64 {
    let v = velocity(q_lps, line.d_m);
    let re = reynolds(v, line.d_m, f);
    let fr = friction(re, line.roughness_m, line.d_m);
    let major = if line.d_m > 0.0 {
        fr * line.length_m / line.d_m
    } else {
        0.0
    };
    (major + line.k_sum) * v * v / (2.0 * G)
}

/// Altura que pide el sistema para mover `q_lps`: pérdidas más el desnivel, m.
pub fn system_head_m(q_lps: f64, line: Line, f: Fluid) -> f64 {
    head_loss_m(q_lps, line, f) + line.rise_m
}

/// Caída de presión, Pa, de una altura en m del fluido.
pub fn pressure_pa(head_m: f64, f: Fluid) -> f64 {
    head_m * f.density * G
}

/// Volumen interior, L.
pub fn volume_l(d_m: f64, length_m: f64) -> f64 {
    area_m2(d_m) * length_m * 1000.0
}

/// Tiempo que tarda el fluido en recorrer la línea, s (infinito sin caudal).
pub fn transit_s(d_m: f64, length_m: f64, q_lps: f64) -> f64 {
    if q_lps <= 0.0 {
        return f64::INFINITY;
    }
    volume_l(d_m, length_m) / q_lps
}

/// Sobrepresión por cierre rápido (Joukowsky): Δp = ρ·a·Δv, Pa.
pub fn joukowsky_pa(density: f64, wave_speed: f64, dv: f64) -> f64 {
    density * wave_speed * dv.abs()
}

/// Presión de vapor del agua, Pa (Antoine, 1–100 °C).
pub fn vapor_pressure_pa(temp_c: f64) -> f64 {
    let t = temp_c.clamp(1.0, 100.0);
    10f64.powf(8.071_31 - 1730.63 / (233.426 + t)) * 133.322
}

/// NPSH disponible en la succión, m: presión sobre el líquido más la altura del nivel sobre la
/// bomba, menos las pérdidas de la succión y la presión de vapor.
pub fn npsh_available_m(
    surface_pa: f64,
    static_head_m: f64,
    suction_loss_m: f64,
    temp_c: f64,
    f: Fluid,
) -> f64 {
    (surface_pa + P_ATM - vapor_pressure_pa(temp_c)) / (f.density * G) + static_head_m
        - suction_loss_m
}

/// Punto de operación: el caudal en que la curva de la bomba `pump(q)` corta la del sistema,
/// por bisección entre 0 y `q_max`. 0 si la bomba no alcanza ni a caudal nulo.
pub fn operating_point(q_max: f64, pump: impl Fn(f64) -> f64, system: impl Fn(f64) -> f64) -> f64 {
    let excess = |q: f64| pump(q) - system(q);
    if q_max <= 0.0 || excess(0.0) <= 0.0 {
        return 0.0;
    }
    if excess(q_max) >= 0.0 {
        return q_max;
    }
    let (mut lo, mut hi) = (0.0, q_max);
    for _ in 0..60 {
        let mid = (lo + hi) / 2.0;
        if excess(mid) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Caudal en que la curva de `pump_head_m` llega a altura 0 (√5·Qₙ).
pub fn runout_lps(nominal_lps: f64) -> f64 {
    nominal_lps * 5f64.sqrt()
}

/// Curva cuadrática de una bomba centrífuga a partir de su punto nominal: H(0) = 1,25·Hₙ y
/// H(Qₙ) = Hₙ.
pub fn pump_head_m(q_lps: f64, nominal_lps: f64, nominal_m: f64) -> f64 {
    if nominal_lps <= 0.0 {
        return 0.0;
    }
    let h0 = 1.25 * nominal_m;
    h0 - (h0 - nominal_m) * (q_lps / nominal_lps).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WATER: Fluid = Fluid {
        density: 1000.0,
        viscosity: 1.0e-3,
    };

    #[test]
    fn friction_matches_known_values() {
        assert!((friction(1000.0, 0.0, 0.026) - 0.064).abs() < 1e-12);
        // Tubo liso a Re = 1e5: Blasius da 0,0178; Swamee-Jain ≈ 0,0180.
        let f = friction(1e5, 0.0, 0.026);
        assert!((f - 0.018).abs() < 0.001, "{f}");
    }

    #[test]
    fn head_loss_and_operating_point() {
        let line = Line {
            d_m: 0.026,
            length_m: 10.0,
            roughness_m: 1.5e-6,
            k_sum: 2.0,
            rise_m: 1.0,
        };
        // 0,5 L/s en DN 25: v ≈ 0,94 m/s.
        assert!((velocity(0.5, 0.026) - 0.9417).abs() < 1e-3);
        let h = head_loss_m(0.5, line, WATER);
        assert!(h > 0.3 && h < 0.6, "{h}");
        let q = operating_point(
            5.0,
            |q| pump_head_m(q, 1.0, 10.0),
            |q| system_head_m(q, line, WATER),
        );
        assert!(q > 1.0 && q < 2.0, "{q}");
        let tighter = Line {
            k_sum: 200.0,
            ..line
        };
        let q2 = operating_point(
            5.0,
            |q| pump_head_m(q, 1.0, 10.0),
            |q| system_head_m(q, tighter, WATER),
        );
        assert!(q2 < q);
    }

    #[test]
    fn water_hammer_and_npsh() {
        // 1 m/s cerrado de golpe en acero: ≈ 12 bar.
        assert!((joukowsky_pa(1000.0, 1200.0, 1.0) - 1.2e6).abs() < 1.0);
        assert!((vapor_pressure_pa(100.0) - P_ATM).abs() < 600.0);
        let cold = npsh_available_m(0.0, 1.0, 0.2, 20.0, WATER);
        let hot = npsh_available_m(0.0, 1.0, 0.2, 95.0, WATER);
        assert!(cold > 10.0 && hot < 3.0, "{cold} {hot}");
    }
}
