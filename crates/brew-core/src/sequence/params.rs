//! Parámetros de los nodos que los necesitan (material, cantidades, distribución del tiempo,
//! probabilidad, atributos…) y el generador de números sembrado con que se muestrean.

use serde::{Deserialize, Serialize};

use crate::id::ElementId;
use crate::materials::Inspection;

/// Tiempo de proceso, en s.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Distribution {
    Fixed(f64),
    Normal {
        mean: f64,
        sd: f64,
    },
    Triangular {
        min: f64,
        mode: f64,
        max: f64,
    },
    Exponential {
        mean: f64,
    },
    /// Lognormal con la media y la desviación de la variable (no de su logaritmo).
    Lognormal {
        mean: f64,
        sd: f64,
    },
}

impl Distribution {
    pub fn label(&self) -> String {
        match *self {
            Self::Fixed(s) => format!("fija {s:.0} s"),
            Self::Normal { mean, sd } => format!("normal {mean:.0} ± {sd:.0} s"),
            Self::Triangular { min, mode, max } => {
                format!("triangular {min:.0}–{mode:.0}–{max:.0} s")
            }
            Self::Exponential { mean } => format!("exponencial, media {mean:.0} s"),
            Self::Lognormal { mean, sd } => format!("lognormal {mean:.0} ± {sd:.0} s"),
        }
    }

    /// La media, para la vista previa.
    pub fn mean(&self) -> f64 {
        match *self {
            Self::Fixed(s) => s,
            Self::Normal { mean, .. } | Self::Exponential { mean } => mean,
            Self::Lognormal { mean, .. } => mean,
            Self::Triangular { min, mode, max } => (min + mode + max) / 3.0,
        }
    }

    pub fn is_valid(&self) -> bool {
        let ok = |v: f64| v.is_finite() && v >= 0.0;
        match *self {
            Self::Fixed(s) => ok(s),
            Self::Normal { mean, sd } => ok(mean) && ok(sd),
            Self::Triangular { min, mode, max } => ok(min) && min <= mode && mode <= max,
            Self::Exponential { mean } => ok(mean) && mean > 0.0,
            Self::Lognormal { mean, sd } => ok(mean) && mean > 0.0 && ok(sd),
        }
    }

    /// Una muestra; nunca negativa.
    pub fn sample(&self, rng: &mut Rng) -> f64 {
        let v = match *self {
            Self::Fixed(s) => s,
            Self::Normal { mean, sd } => {
                // Box-Muller.
                let (u1, u2) = (rng.unit().max(1e-12), rng.unit());
                mean + sd * (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
            }
            Self::Triangular { min, mode, max } => {
                let u = rng.unit();
                let span = max - min;
                if span <= 0.0 {
                    return min;
                }
                let c = (mode - min) / span;
                if u < c {
                    min + (u * span * (mode - min)).sqrt()
                } else {
                    max - ((1.0 - u) * span * (max - mode)).sqrt()
                }
            }
            Self::Exponential { mean } => -mean * (1.0 - rng.unit()).max(1e-12).ln(),
            Self::Lognormal { mean, sd } => {
                let s2 = (1.0 + (sd / mean).powi(2)).ln();
                let (u1, u2) = (rng.unit().max(1e-12), rng.unit());
                let n = (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos();
                (mean.ln() - s2 / 2.0 + s2.sqrt() * n).exp()
            }
        };
        v.max(0.0)
    }
}

/// SplitMix64: pequeño, determinista y suficiente para muestrear tiempos y decisiones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rng(pub u64);

impl Rng {
    /// Semilla derivada de un texto (el id de la secuencia), siempre la misma.
    pub fn seeded(text: &str) -> Self {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in text.bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
        Self(h)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// En [0, 1).
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attribute {
    pub key: String,
    pub value: String,
}

/// Qué pasa con la entidad al salir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Disposal {
    #[default]
    Consumed,
    Rejected,
    Returned,
}

impl Disposal {
    pub const ALL: [Disposal; 3] = [Self::Consumed, Self::Rejected, Self::Returned];

    pub fn label(self) -> &'static str {
        match self {
            Self::Consumed => "consumida",
            Self::Rejected => "rechazada",
            Self::Returned => "devuelta al proveedor",
        }
    }
}

/// Parámetros por clase de nodo; los que no aplican quedan en su valor por defecto.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StepParams {
    /// Create, Almacenamiento: material.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material_id: Option<ElementId>,
    /// Create: proveedor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplier_id: Option<ElementId>,
    /// Create, Almacenamiento: cantidad en la unidad del material.
    pub quantity: f64,
    /// Create: entidades que llegan; Batch: cuántas se agrupan; Separate: en cuántas.
    pub count: u32,
    /// Create: s entre llegadas.
    pub interval_s: f64,
    /// Retardo, Process: tiempo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<Distribution>,
    /// Process: entidades atendidas a la vez (recurso).
    pub capacity: u32,
    /// Process: equipo que encender mientras atiende.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<ElementId>,
    /// Decide: probabilidad de «Sí», 0 a 1; sin ella decide por condición.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chance: Option<f64>,
    /// Assign.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assign: Vec<Attribute>,
    /// Proceso predefinido: secuencia que ejecuta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call: Option<ElementId>,
    /// Batch: receta del lote de producción que reserva.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipe_id: Option<ElementId>,
    /// Almacenamiento, Dispose: dictamen que registra sobre el lote de la entidad.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inspection: Option<Inspection>,
    pub disposal: Disposal,
    /// Entrada manual: campos que se capturan.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<String>,
    /// Create, Almacenamiento: ubicación.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub location: String,
    /// Create: tiempo entre llegadas sorteado; sin él, `interval_s` fijo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interarrival: Option<Distribution>,
    /// Clase del tiempo que pasa la entidad en el paso; sin ella, la del tipo de nodo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<super::ValueClass>,
    /// Process: si al llegar ya esperan tantas y el recurso está lleno, la entidad no se
    /// forma (*balk*) y sale por «No» (o se va). Capacidad del sistema = capacidad + esto.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue_limit: Option<u32>,
    /// Process: paciencia sorteada al llegar; si espera más en la fila, renuncia (*renege*)
    /// y sale por «No» (o se va).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patience: Option<Distribution>,
    /// Transport: nodos de la red de transporte de origen y destino. `count` son las cargas
    /// (líneas del pedido) y `quantity` lo que lleva cada una, para la capacidad.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_node: Option<ElementId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_node: Option<ElementId>,
    /// Transport: tipo de vehículo; sin él, el libre más cercano.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vehicle_kind: Option<crate::transport::VehicleKind>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_samples_and_never_negative() {
        let d = Distribution::Normal {
            mean: 10.0,
            sd: 30.0,
        };
        let (mut a, mut b) = (Rng::seeded("sq"), Rng::seeded("sq"));
        let xs: Vec<f64> = (0..50).map(|_| d.sample(&mut a)).collect();
        let ys: Vec<f64> = (0..50).map(|_| d.sample(&mut b)).collect();
        assert_eq!(xs, ys);
        assert!(xs.iter().all(|x| *x >= 0.0));
        let t = Distribution::Triangular {
            min: 5.0,
            mode: 8.0,
            max: 20.0,
        };
        assert!(
            (0..200)
                .map(|_| t.sample(&mut a))
                .all(|x| (5.0..=20.0).contains(&x))
        );
        let mean: f64 = (0..4000)
            .map(|_| Distribution::Exponential { mean: 4.0 }.sample(&mut a))
            .sum::<f64>()
            / 4000.0;
        assert!((mean - 4.0).abs() < 0.4, "{mean}");
    }
}
