//! Lista de instrumentos por variable y el selector de valores fijos (variable, señal, clase
//! RTD) de la ficha.

use brew_core::{Plant, SensorKind};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::{Choice, Select},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::act_cx;

pub fn list(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Vec<AnyElement> {
    let colors = &cx.theme().colors;
    SensorKind::ALL
        .into_iter()
        .map(|v| {
            let rows = plant
                .project
                .instruments
                .iter()
                .filter(|t| t.variable == v)
                .map(|t| {
                    let pick = t.id.clone();
                    let on = w.form.instrument.as_ref() == Some(&t.id);
                    let used = plant
                        .project
                        .sensors
                        .iter()
                        .filter(|s| s.instrument.as_ref() == Some(&t.id))
                        .count();
                    let label = match used {
                        0 => format!("{} · {}", t.letters(), t.name),
                        n => format!("{} · {} ({n} montados)", t.letters(), t.name),
                    };
                    Button::new(format!("inst-{}", t.id), label)
                        .variant(if on {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .full_width()
                        .on_click(act_cx(this, move |w, cx| {
                            w.open_instrument(Some(pick.clone()), cx)
                        }))
                });
            div()
                .flex()
                .flex_col()
                .child(div().text_xs().text_color(colors.fg_muted).child(format!(
                    "{} ({})",
                    v.label(),
                    v.letter()
                )))
                .children(rows)
                .into_any_element()
        })
        .collect()
}

pub fn select<T: Copy + PartialEq + 'static>(
    id: &'static str,
    all: &[T],
    label: fn(T) -> String,
    current: Option<T>,
    this: &Entity<PlantWindow>,
    set: fn(&mut PlantWindow, T),
) -> Select {
    let key = |t: T| all.iter().position(|a| *a == t).unwrap_or(0).to_string();
    let choices: Vec<Choice> = all
        .iter()
        .map(|t| Choice::new(key(*t), label(*t)))
        .collect();
    let all = all.to_vec();
    let this = this.clone();
    let mut s = crate::views::form::select(id, choices, None, "Sin opciones");
    if let Some(c) = current {
        s = s.selected(key(c));
    }
    s.on_change(move |v, _, cx| {
        let Some(t) = v.parse::<usize>().ok().and_then(|i| all.get(i).copied()) else {
            return;
        };
        this.update(cx, |w, cx| {
            set(w, t);
            cx.notify();
        })
    })
}
