//! Editor de una distribución dentro de `Supply`: forma y sus parámetros (la media se conserva
//! al cambiar de forma).

use brew_core::Distribution;
use brew_core::supply::Supply;
use gpui::{AnyElement, Entity};

use crate::app::PlantWindow;
use crate::views::doc_fields::{num, pick};

const KINDS: [(&str, &str); 5] = [
    ("fija", "Fija"),
    ("normal", "Normal (sin negativos)"),
    ("triangular", "Triangular"),
    ("exponencial", "Exponencial"),
    ("lognormal", "Lognormal"),
];

fn kind(d: &Distribution) -> &'static str {
    match d {
        Distribution::Fixed(_) => "fija",
        Distribution::Normal { .. } => "normal",
        Distribution::Triangular { .. } => "triangular",
        Distribution::Exponential { .. } => "exponencial",
        Distribution::Lognormal { .. } => "lognormal",
    }
}

fn with_kind(d: Distribution, k: &str) -> Distribution {
    let mean = d.mean();
    match k {
        "normal" => Distribution::Normal {
            mean,
            sd: mean * 0.2,
        },
        "triangular" => Distribution::Triangular {
            min: mean * 0.5,
            mode: mean,
            max: mean * 1.5,
        },
        "exponencial" => Distribution::Exponential { mean },
        "lognormal" => Distribution::Lognormal {
            mean,
            sd: mean * 0.3,
        },
        _ => Distribution::Fixed(mean),
    }
}

/// Los campos de la distribución `d`; `put` la escribe de vuelta en el bloque.
pub(super) fn dist(
    id: &str,
    label: &str,
    unit: &'static str,
    d: Distribution,
    can: bool,
    this: &Entity<PlantWindow>,
    put: impl Fn(&mut Supply, Distribution) + Clone + 'static,
) -> Vec<AnyElement> {
    let kinds = KINDS
        .iter()
        .map(|(k, t)| (k.to_string(), t.to_string()))
        .collect();
    let mut out = vec![pick::<Supply>(
        format!("{id}-forma"),
        label,
        kinds,
        kind(&d),
        can,
        this,
        {
            let put = put.clone();
            move |s, k| put(s, with_kind(d, &k))
        },
    )];
    let field = |suffix: &str, name: &str, v: f64, f: fn(Distribution, f64) -> Distribution| {
        let put = put.clone();
        num::<Supply>(
            format!("{id}-{suffix}"),
            name,
            unit,
            "",
            v,
            this,
            move |s, x| put(s, f(d, x)),
        )
    };
    match d {
        Distribution::Fixed(v) => out.push(field("v", "Valor", v, |_, x| Distribution::Fixed(x))),
        Distribution::Exponential { mean } => out.push(field("media", "Media", mean, |_, x| {
            Distribution::Exponential { mean: x }
        })),
        Distribution::Normal { mean, sd } => {
            out.push(field("media", "Media", mean, |d, x| match d {
                Distribution::Normal { sd, .. } => Distribution::Normal { mean: x, sd },
                d => d,
            }));
            out.push(field("sd", "Desviación", sd, |d, x| match d {
                Distribution::Normal { mean, .. } => Distribution::Normal { mean, sd: x },
                d => d,
            }));
        }
        Distribution::Lognormal { mean, sd } => {
            out.push(field("media", "Media", mean, |d, x| match d {
                Distribution::Lognormal { sd, .. } => Distribution::Lognormal { mean: x, sd },
                d => d,
            }));
            out.push(field("sd", "Desviación", sd, |d, x| match d {
                Distribution::Lognormal { mean, .. } => Distribution::Lognormal { mean, sd: x },
                d => d,
            }));
        }
        Distribution::Triangular { min, mode, max } => {
            out.push(field("min", "Mínimo", min, |d, x| match d {
                Distribution::Triangular { mode, max, .. } => {
                    Distribution::Triangular { min: x, mode, max }
                }
                d => d,
            }));
            out.push(field("moda", "Más probable", mode, |d, x| match d {
                Distribution::Triangular { min, max, .. } => {
                    Distribution::Triangular { min, mode: x, max }
                }
                d => d,
            }));
            out.push(field("max", "Máximo", max, |d, x| match d {
                Distribution::Triangular { min, mode, .. } => {
                    Distribution::Triangular { min, mode, max: x }
                }
                d => d,
            }));
        }
    }
    out
}
