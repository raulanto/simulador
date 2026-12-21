//! Detalle del material elegido en la pestaña «Materiales»: datos, clase con su rango,
//! existencias, sus lotes y sus movimientos recientes.

use brew_core::{Material, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::materials::lot_row;
use crate::views::store_text::{material_name, qty, unit};
use crate::views::{act, form};

pub fn detail(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    m: &Material,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let inv = &p.inventory;
    let supplier = m
        .supplier_id
        .as_ref()
        .and_then(|id| inv.supplier(id))
        .map_or("—".to_string(), |s| s.name.clone());
    let class = inv.class_of(&m.id);
    let moves = inv
        .movements()
        .iter()
        .rev()
        .filter(|mv| inv.lot(&mv.lot_id).is_some_and(|l| l.material_id == m.id))
        .take(30)
        .map(|mv| {
            format!(
                "#{} · {} · {} · {} {}{}",
                mv.seq,
                mv.kind.label(),
                mv.lot_id,
                qty(mv.quantity),
                unit(p, &m.id),
                if mv.reason.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", mv.reason)
                }
            )
        });
    form::section("Detalle", "", cx)
        .child(form::fact(
            "Material",
            format!("{} · {}", m.code, material_name(p, &m.id)),
            cx,
        ))
        .child(form::fact("Proveedor", supplier, cx))
        .child(form::fact(
            "Clase",
            class.map_or("sin clase".to_string(), |c| {
                let range = match (c.min_c, c.max_c) {
                    (None, None) => String::new(),
                    (a, b) => format!(
                        " · {} a {} °C",
                        a.map_or("…".into(), |x| x.to_string()),
                        b.map_or("…".into(), |x| x.to_string())
                    ),
                };
                format!("{} · {}{range}", c.code, c.name)
            }),
            cx,
        ))
        .child(form::fact(
            "Existencias",
            format!(
                "{} disponible de {} {} · reorden {}",
                qty(inv.available_of(&m.id)),
                qty(inv.on_hand_of(&m.id)),
                m.unit.symbol(),
                qty(m.reorder_point)
            ),
            cx,
        ))
        .child(
            Button::new("pag-ver-todos", "Ver todos los lotes")
                .variant(ButtonVariant::Ghost)
                .on_click(act(this, |w| w.form.pages.material = None)),
        )
        .children(
            inv.lots_of(&m.id)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .map(|l| lot_row(w, plant, this, &l.id, true, cx)),
        )
        .child(
            div()
                .pt_2()
                .text_xs()
                .text_color(colors.fg_muted)
                .child("Movimientos recientes"),
        )
        .children(moves.map(|t| div().text_xs().child(t)))
        .into_any_element()
}
