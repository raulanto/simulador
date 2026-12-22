//! Campos de «Mantenimiento y turnos»: los de `views::doc_fields` sobre `Manufacturing` y la
//! distribución de una falla.

use brew_core::manufacturing::{Life, Manufacturing};
use gpui::{AnyElement, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::{doc_fields as f, format};

pub use f::row;

pub fn num(
    id: String,
    label: &str,
    unit: &str,
    help: &str,
    v: f64,
    this: &Entity<PlantWindow>,
    set: impl Fn(&mut Manufacturing, f64) + 'static,
) -> AnyElement {
    f::num::<Manufacturing>(id, label, unit, help, v, this, set)
}

pub fn text(
    id: String,
    label: &str,
    v: &str,
    this: &Entity<PlantWindow>,
    set: impl Fn(&mut Manufacturing, String) + 'static,
) -> AnyElement {
    f::text::<Manufacturing>(id, label, v, this, set)
}

pub fn switch(
    id: String,
    label: &str,
    on: bool,
    can: bool,
    this: &Entity<PlantWindow>,
    set: impl Fn(&mut Manufacturing, bool) + 'static,
) -> AnyElement {
    f::switch::<Manufacturing>(id, label, on, can, this, set)
}

pub fn pick(
    id: String,
    label: &str,
    choices: Vec<(String, String)>,
    selected: &str,
    can: bool,
    this: &Entity<PlantWindow>,
    set: impl Fn(&mut Manufacturing, String) + 'static,
) -> AnyElement {
    f::pick::<Manufacturing>(id, label, choices, selected, can, this, set)
}

pub fn remove(
    id: String,
    this: &Entity<PlantWindow>,
    g: impl Fn(&mut Manufacturing) + 'static,
) -> AnyElement {
    f::remove::<Manufacturing>(id, this, g)
}

/// Distribución: forma y sus parámetros. `get` y `put` llegan al `Life` dentro de la config.
pub fn life(
    id: &str,
    label: &str,
    unit: &'static str,
    l: Life,
    can: bool,
    this: &Entity<PlantWindow>,
    put: impl Fn(&mut Manufacturing, Life) + Clone + 'static,
) -> Vec<AnyElement> {
    let kinds = Life::KINDS
        .iter()
        .map(|(k, t)| (k.to_string(), t.to_string()))
        .collect();
    let mut out = vec![pick(
        format!("{id}-forma"),
        label,
        kinds,
        l.kind(),
        can,
        this,
        {
            let put = put.clone();
            move |m, k| put(m, l.with_kind(&k))
        },
    )];
    let field = |suffix: &str, name: &str, v: f64, f: fn(Life, f64) -> Life| {
        let put = put.clone();
        num(
            format!("{id}-{suffix}"),
            name,
            unit,
            "",
            v,
            this,
            move |m, x| put(m, f(l, x)),
        )
    };
    match l {
        Life::Fixed(v) => out.push(field("v", "Valor", v, |_, x| Life::Fixed(x))),
        Life::Exponential { mean } => out.push(field("media", "Media", mean, |_, x| {
            Life::Exponential { mean: x }
        })),
        Life::Weibull { shape, scale } => {
            out.push(num(
                format!("{id}-k"),
                "Forma k",
                "",
                "k < 1 fallas tempranas, k = 1 al azar, k > 1 desgaste",
                shape,
                this,
                {
                    let put = put.clone();
                    move |m, x| {
                        if let Life::Weibull { scale, .. } = l {
                            put(m, Life::Weibull { shape: x, scale })
                        }
                    }
                },
            ));
            out.push(field("eta", "Escala η", scale, |l, x| match l {
                Life::Weibull { shape, .. } => Life::Weibull { shape, scale: x },
                o => o,
            }));
        }
        Life::Triangular { min, mode, max } => {
            out.push(field("min", "Mínimo", min, |l, x| match l {
                Life::Triangular { mode, max, .. } => Life::Triangular { min: x, mode, max },
                o => o,
            }));
            out.push(field("moda", "Moda", mode, |l, x| match l {
                Life::Triangular { min, max, .. } => Life::Triangular { min, mode: x, max },
                o => o,
            }));
            out.push(field("max", "Máximo", max, |l, x| match l {
                Life::Triangular { min, mode, .. } => Life::Triangular { min, mode, max: x },
                o => o,
            }));
        }
    }
    out.push(
        div()
            .text_xs()
            .child(format!("media {} {unit}", format::number(l.mean())))
            .into_any_element(),
    );
    out
}
