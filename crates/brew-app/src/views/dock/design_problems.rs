//! Vista «Problemas de diseño»: los errores y avisos de diseño de todas las líneas (PN, material,
//! velocidad, pendiente, reducciones, tramos muertos, cruces, designaciones) y los de
//! nomenclatura (tags ISA-5.1, series por área, señales). Clic en una fila: elige la tubería o
//! el equipo en el plano; doble clic: abre su pestaña de línea o la guía de nomenclatura.

use brew_core::Plant;
use brew_core::piping::check::{self, Level};
use ely_gpui_component::{
    data_display::{Badge, Tone},
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use crate::app::PlantWindow;

pub fn design_problems(
    plant: &Plant,
    id: u32,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let mut problems = check::problems(p);
    problems.sort_by_key(|x| x.level);
    let rows = problems.into_iter().enumerate().map(|(i, x)| {
        let name = p
            .connections
            .iter()
            .find(|c| c.id == x.connection_id)
            .and_then(|c| p.designation(c))
            .unwrap_or_else(|| x.connection_id.0.clone());
        let (label, tone) = match x.level {
            Level::Error => ("Error", Tone::Danger),
            Level::Warning => ("Aviso", Tone::Warning),
        };
        let (line, this) = (x.connection_id.clone(), this.clone());
        div()
            .id(("problema-diseno", id as usize * 4096 + i))
            .flex()
            .items_center()
            .gap_2()
            .py_1()
            .text_sm()
            .border_b_1()
            .border_color(colors.border)
            .hover(|s| s.bg(colors.surface))
            .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                let (line, double) = (line.clone(), e.click_count == 2);
                this.update(cx, |w, cx| {
                    w.select_pipe(line.clone());
                    w.show_inspector = true;
                    if double {
                        w.open_line(line, cx);
                    }
                    cx.notify();
                })
            })
            .child(Badge::new(label).tone(tone))
            .child(div().w_48().flex_none().truncate().child(name))
            .child(div().flex_1().min_w_0().child(x.text))
    });
    // Nomenclatura (tags, áreas y señales): clic elige el equipo; doble clic abre la guía.
    let names = brew_core::drawing::name_problems(p)
        .into_iter()
        .enumerate()
        .map(|(i, x)| {
            let (target, this) = (
                p.sensor(&x.id)
                    .map_or(x.id.clone(), |s| s.equipment_id.clone()),
                this.clone(),
            );
            div()
                .id(("problema-nombre", id as usize * 4096 + 2048 + i))
                .flex()
                .items_center()
                .gap_2()
                .py_1()
                .text_sm()
                .border_b_1()
                .border_color(colors.border)
                .hover(|s| s.bg(colors.surface))
                .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                    let double = e.click_count == 2;
                    this.update(cx, |w, cx| {
                        w.select(target.clone(), false);
                        if double {
                            w.open_sheet(crate::app::store_form::Sheet::NamingGuide);
                        }
                        cx.notify();
                    })
                })
                .child(Badge::new("Nomenclatura").tone(Tone::Warning))
                .child(div().w_48().flex_none().truncate().child(x.tag))
                .child(div().flex_1().min_w_0().child(x.message))
        });
    // Montaje: lo que debería ir anclado a un recipiente y está suelto. Clic lo elige.
    let anchors = brew_core::equipment::anchor::problems(p)
        .into_iter()
        .enumerate()
        .map(|(i, (target, tag, message))| {
            let this = this.clone();
            div()
                .id(("problema-ancla", id as usize * 4096 + 3072 + i))
                .flex()
                .items_center()
                .gap_2()
                .py_1()
                .text_sm()
                .border_b_1()
                .border_color(colors.border)
                .hover(|s| s.bg(colors.surface))
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    this.update(cx, |w, cx| {
                        w.select(target.clone(), false);
                        w.show_inspector = true;
                        cx.notify();
                    })
                })
                .child(Badge::new("Montaje").tone(Tone::Warning))
                .child(div().w_48().flex_none().truncate().child(tag))
                .child(div().flex_1().min_w_0().child(message))
        });
    // Eléctrico: carga sin circuito, tensión, protección o cable. Clic abre la lista de cargas
    // (o elige el equipo si el aviso es de una carga).
    let electrical = brew_core::electrical::problems(p)
        .into_iter()
        .enumerate()
        .map(|(i, (target, tag, message))| {
            let this = this.clone();
            div()
                .id(("problema-electrico", id as usize * 4096 + 3584 + i))
                .flex()
                .items_center()
                .gap_2()
                .py_1()
                .text_sm()
                .border_b_1()
                .border_color(colors.border)
                .hover(|s| s.bg(colors.surface))
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    this.update(cx, |w, cx| {
                        let is_equipment = w
                            .plant
                            .as_ref()
                            .is_ok_and(|p| p.project.equipment(&target).is_some());
                        if is_equipment {
                            w.select(target.clone(), false);
                            w.show_inspector = true;
                        }
                        w.open_sheet(crate::app::store_form::Sheet::LoadList);
                        cx.notify();
                    })
                })
                .child(Badge::new("Eléctrico").tone(Tone::Warning))
                .child(div().w_48().flex_none().truncate().child(tag))
                .child(div().flex_1().min_w_0().child(message))
        });
    let rows: Vec<_> = rows
        .map(IntoElement::into_any_element)
        .chain(names.map(IntoElement::into_any_element))
        .chain(anchors.map(IntoElement::into_any_element))
        .chain(electrical.map(IntoElement::into_any_element))
        .collect();
    let empty = rows.is_empty().then(|| {
        div()
            .text_sm()
            .text_color(colors.fg_muted)
            .child("Sin problemas de diseño.")
    });
    div()
        .id(("problemas-diseno", id as usize))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .children(rows)
        .children(empty)
}
