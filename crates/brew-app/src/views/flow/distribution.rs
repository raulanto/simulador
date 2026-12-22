//! Tiempo de un Process o un Retardo: tipo de distribución, sus parámetros y una vista previa
//! (histograma de 400 muestras con semilla fija, la misma que usará el motor si no cambia).

use brew_core::{Distribution, ElementId, Rng};
use ely_gpui_component::{forms::Choice, theme::ActiveTheme};
use gpui::{App, Entity, ParentElement, Styled, div, px};

use super::fields::{choose, number};
use crate::app::sequence_window::SequenceWindow;

/// Tipo de distribución, sus parámetros y un histograma de 400 muestras con semilla fija.
pub(super) fn distribution(
    d: Option<Distribution>,
    this: &Entity<SequenceWindow>,
    id: &ElementId,
    cx: &App,
) -> gpui::Div {
    let colors = &cx.theme().colors;
    let kind = match d {
        None => "-",
        Some(Distribution::Fixed(_)) => "fija",
        Some(Distribution::Normal { .. }) => "normal",
        Some(Distribution::Triangular { .. }) => "triangular",
        Some(Distribution::Exponential { .. }) => "exponencial",
        Some(Distribution::Lognormal { .. }) => "lognormal",
    };
    let mean = d.map_or(60.0, |d| d.mean());
    let pick_kind = choose(
        "dist",
        "Distribución",
        vec![
            Choice::new("-", "— sin tiempo —"),
            Choice::new("fija", "Fija"),
            Choice::new("normal", "Normal"),
            Choice::new("triangular", "Triangular"),
            Choice::new("exponencial", "Exponencial"),
            Choice::new("lognormal", "Lognormal"),
        ],
        kind.into(),
        (this, id),
        move |s, v| {
            s.params.duration = match v.as_str() {
                "fija" => Some(Distribution::Fixed(mean)),
                "normal" => Some(Distribution::Normal {
                    mean,
                    sd: mean * 0.1,
                }),
                "triangular" => Some(Distribution::Triangular {
                    min: mean * 0.5,
                    mode: mean,
                    max: mean * 1.5,
                }),
                "exponencial" => Some(Distribution::Exponential { mean }),
                "lognormal" => Some(Distribution::Lognormal {
                    mean,
                    sd: mean * 0.25,
                }),
                _ => None,
            }
        },
    );
    let range = (0.0, 2_000_000.0, 10.0);
    let field = |key: &str, label: &'static str, v: f64, f: fn(&mut Distribution, f64)| {
        number(key, label, v, range, "s", (this, id), move |s, x| {
            if let Some(d) = &mut s.params.duration {
                f(d, x);
            }
        })
    };
    let params: Vec<gpui::Div> = match d {
        None => vec![],
        Some(Distribution::Fixed(v)) => vec![field("fija", "Tiempo", v, |d, x| {
            *d = Distribution::Fixed(x)
        })],
        Some(Distribution::Normal { mean, sd }) => vec![
            field("media", "Media", mean, |d, x| {
                if let Distribution::Normal { mean, .. } = d {
                    *mean = x
                }
            }),
            field("sd", "Desviación", sd, |d, x| {
                if let Distribution::Normal { sd, .. } = d {
                    *sd = x
                }
            }),
        ],
        Some(Distribution::Triangular { min, mode, max }) => vec![
            field("min", "Mínimo", min, |d, x| {
                if let Distribution::Triangular { min, .. } = d {
                    *min = x
                }
            }),
            field("moda", "Más probable", mode, |d, x| {
                if let Distribution::Triangular { mode, .. } = d {
                    *mode = x
                }
            }),
            field("max", "Máximo", max, |d, x| {
                if let Distribution::Triangular { max, .. } = d {
                    *max = x
                }
            }),
        ],
        Some(Distribution::Exponential { mean }) => vec![field("media", "Media", mean, |d, x| {
            *d = Distribution::Exponential { mean: x }
        })],
        Some(Distribution::Lognormal { mean, sd }) => vec![
            field("media", "Media", mean, |d, x| {
                if let Distribution::Lognormal { mean, .. } = d {
                    *mean = x
                }
            }),
            field("sd", "Desviación", sd, |d, x| {
                if let Distribution::Lognormal { sd, .. } = d {
                    *sd = x
                }
            }),
        ],
    };
    let preview = d.filter(|d| d.is_valid()).map(|d| {
        let mut rng = Rng::seeded("vista previa");
        let xs: Vec<f64> = (0..400).map(|_| d.sample(&mut rng)).collect();
        let (lo, hi) = xs
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
        let mut bins = [0u32; 16];
        for x in &xs {
            let k = if hi > lo {
                ((x - lo) / (hi - lo) * 15.999) as usize
            } else {
                0
            };
            bins[k.min(15)] += 1;
        }
        let top = f64::from(*bins.iter().max().unwrap_or(&1).max(&1));
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap(px(2.0))
                    .h(px(48.0))
                    .children(bins.map(|b| {
                        div()
                            .flex_1()
                            .h(px((f64::from(b) / top * 46.0) as f32 + 1.0))
                            .bg(colors.accent)
                            .rounded_sm()
                    })),
            )
            .child(div().text_xs().text_color(colors.fg_muted).child(format!(
                "{} · media {:.0} s · entre {:.0} y {:.0} s",
                d.label(),
                d.mean(),
                lo,
                hi
            )))
    });
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(pick_kind)
        .children(params)
        .children(preview)
}
