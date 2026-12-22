//! Pestaña «General»: tipo, área (por posición o puesta a mano), posición, tamaño, potencia y
//! los botones de ancho y alto.

use brew_core::{EditCommand, Equipment, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::scale::format_length;
use crate::views::act;

fn row(label: &'static str, value: String, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .justify_between()
        .gap_2()
        .text_sm()
        .child(div().text_color(cx.theme().colors.fg_muted).child(label))
        .child(value)
}

pub fn general(
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(row("Tipo", e.kind.label().into(), cx))
        .child(area_row(e, plant, this, cx))
        .children(anchor_row(e, plant, this, cx))
        .child(row(
            "Posición",
            format!("{:.0}, {:.0} mm", e.position.x, e.position.y),
            cx,
        ))
        .child(row(
            "Tamaño",
            format!(
                "{} × {}",
                format_length(e.size.width),
                format_length(e.size.height)
            ),
            cx,
        ))
        .child(row(
            "Potencia",
            e.power_w.map_or("—".into(), |p| format!("{p:.0} W")),
            cx,
        ))
        .child(resize_buttons(e, plant.grid().step_mm, this))
}

/// Área del equipo y quién la decide: su posición o una asignación a mano, con el menú para
/// cambiarla o volver a la automática.
fn area_row(
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let p = &plant.project;
    let by_hand = p.assigned_area(e).is_some();
    let shown = p.area_of(e).map_or("Sin área".to_string(), |a| a.title());
    let how = if by_hand { "a mano" } else { "por posición" };
    let options = std::iter::once((None, "Automática (por posición)".to_string())).chain(
        p.drawing
            .areas
            .iter()
            .map(|a| (Some(a.id.clone()), a.title())),
    );
    let id = e.id.clone();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .text_sm()
        .child(div().text_color(cx.theme().colors.fg_muted).child("Área"))
        .child(crate::views::rules::menu(
            format!("area-equipo-{}", e.id),
            format!("{shown} ({how})"),
            options,
            !e.style.locked,
            this,
            move |w, area_id, _| {
                w.edit(EditCommand::AssignArea {
                    equipment_id: id.clone(),
                    area_id,
                })
            },
        ))
}

/// Recipiente donde va anclado lo que se monta (resistencia, extractor, difusor), con el menú
/// para anclarlo a otro o soltarlo. También se ancla soltándolo sobre el recipiente.
fn anchor_row(
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Option<impl IntoElement> {
    if !e.kind.mountable() {
        return None;
    }
    let p = &plant.project;
    let shown = e
        .mounted_on
        .as_ref()
        .and_then(|h| p.equipment(h))
        .map_or("Suelto (sin anclar)".to_string(), |h| {
            format!("⚓ {}", h.tag)
        });
    let options = std::iter::once((None, "Suelto".to_string())).chain(
        p.equipment.iter().filter(|h| h.kind.can_host()).map(|h| {
            (
                Some(h.id.clone()),
                format!("{} · {}", h.tag, h.kind.label()),
            )
        }),
    );
    let id = e.id.clone();
    Some(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .text_sm()
            .child(
                div()
                    .text_color(cx.theme().colors.fg_muted)
                    .child("Anclado a"),
            )
            .child(crate::views::rules::menu(
                format!("ancla-equipo-{}", e.id),
                shown,
                options,
                !e.style.locked,
                this,
                move |w, host, _| {
                    w.edit(EditCommand::Anchor {
                        equipment_id: id.clone(),
                        host,
                    })
                },
            )),
    )
}

fn resize_buttons(e: &Equipment, step: f64, this: &Entity<PlantWindow>) -> impl IntoElement {
    let button = |key: &'static str, label: &'static str, dw: f64, dh: f64| {
        let (id, size) = (e.id.clone(), e.size);
        Button::new(key, label)
            .variant(ButtonVariant::Secondary)
            .on_click(act(this, move |w| w.resize_by(id.clone(), size, dw, dh)))
    };
    div()
        .flex()
        .flex_wrap()
        .gap_1()
        .child(button("ancho-menos", "Ancho −", -step, 0.0))
        .child(button("ancho-mas", "Ancho +", step, 0.0))
        .child(button("alto-menos", "Alto −", 0.0, -step))
        .child(button("alto-mas", "Alto +", 0.0, step))
}
