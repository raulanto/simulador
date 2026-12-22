//! Panel lateral «Dibujo P&ID», compacto: arriba solo las propiedades de lo elegido en el plano
//! (una anotación o un área) y una barra de iconos; las listas y formularios completos
//! (señales, anotaciones, áreas) quedan plegados en «Avanzado». Las herramientas de dibujo
//! están en la barra P&ID del plano y las marcas en el banco de símbolos; las pestañas grandes
//! (Áreas, Hoja y rótulo, Leyenda, Guía) siguen en el menú «P&ID».

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    layout::{Accordion, AccordionItem},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use crate::app::store_form::Sheet;
use crate::app::{PlantWindow, Side, Tool};
use crate::views::{act, act_cx, form};

pub fn drawing_panel(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let hint = match (w.tool, &w.form.pid.signal_from) {
        (Tool::Signal, None) => "Señal: pulsa en el instrumento o equipo de origen y suelta (o clic) en el destino; el tipo se elige en la barra flotante.".to_string(),
        (Tool::Signal, Some(from)) => format!(
            "Señal desde {}: suelta o clic en el destino. Esc cancela.",
            plant.project.sensor(from).map(|s| s.tag.clone()).or_else(|| plant.project.equipment(from).map(|e| e.tag.clone())).unwrap_or_default()
        ),
        _ => "Clic en la etiqueta de un área o en una anotación para editarla aquí; doble clic edita su texto en el plano.".to_string(),
    };
    let signal_on = w.tool == Tool::Signal;
    let icons = div()
        .flex()
        .gap_1()
        .child(
            IconButton::new("panel-senal", IconName::Spline)
                .tooltip(if signal_on {
                    "Trazando señal… (clic para dejar de trazar)"
                } else {
                    "Trazar señal en el plano"
                })
                .variant(if signal_on {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(act(&this, |w| {
                    w.set_tool(if w.tool == Tool::Signal {
                        Tool::Select
                    } else {
                        Tool::Signal
                    });
                    w.form.pid.signal_from = None;
                })),
        )
        .child(
            IconButton::new("panel-banco", IconName::Shapes)
                .tooltip("Banco de símbolos (marcas, conectores, FC/FO…)")
                .variant(ButtonVariant::Ghost)
                .on_click(act(&this, |w| w.side = Side::Bank)),
        )
        .child(
            IconButton::new("panel-areas-tab", IconName::Square)
                .tooltip("Áreas en pestaña")
                .variant(ButtonVariant::Ghost)
                .on_click(act(&this, |w| w.open_sheet(Sheet::Areas))),
        )
        .child(
            IconButton::new("panel-hoja-tab", IconName::LayoutGrid)
                .tooltip("Hoja y rótulo")
                .variant(ButtonVariant::Ghost)
                .on_click(act_cx(&this, |w, cx| w.open_page_setup(cx))),
        );
    // Lo elegido: una anotación o un área (con su numeración).
    let note = super::marks::note_editor(w, plant, &this, cx).map(|ed| {
        let kind = w
            .form
            .pid
            .note
            .as_ref()
            .and_then(|id| {
                plant
                    .project
                    .drawing
                    .annotations
                    .iter()
                    .find(|a| &a.id == id)
            })
            .map_or("", |a| a.kind.label());
        form::section("Anotación elegida", kind, cx)
            .child(ed)
            .into_any_element()
    });
    let mut areas = super::areas::area_sections(w, plant, &this, cx).into_iter();
    let area_list = areas.next();
    let chosen: Vec<_> = match note {
        Some(n) => vec![n],
        None if w.form.pid.area_draft.is_some() => areas.collect(),
        None => vec![],
    };
    let advanced = Accordion::new("dibujo-avanzado")
        .multiple()
        .item(
            AccordionItem::new("Avanzado · señales y anotaciones")
                .children(super::marks::mark_sections(w, plant, &this, false, cx)),
        )
        .item(AccordionItem::new("Avanzado · áreas").children(area_list));
    div()
        .id("panel-dibujo")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_3()
        .overflow_y_scroll()
        .child(icons)
        .child(div().text_xs().text_color(colors.fg_muted).child(hint))
        .children(chosen)
        .child(advanced)
}
