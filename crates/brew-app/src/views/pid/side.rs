//! Panel lateral «Dibujo P&ID»: al elegir un área, una anotación o al trazar una señal en el
//! plano, aquí se ven y editan sus propiedades sin abrir una pestaña. Las pestañas grandes
//! (Áreas completas, Hoja y rótulo, Leyenda, Guía) siguen en el menú «P&ID».

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use crate::app::store_form::Sheet;
use crate::app::{PlantWindow, Tool};
use crate::views::{act, act_cx};

pub fn drawing_panel(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let hint = match (w.tool, &w.form.pid.signal_from) {
        (Tool::Signal, None) => "Señal: clic en el instrumento o equipo de origen.".to_string(),
        (Tool::Signal, Some(from)) => format!(
            "Señal desde {}: clic en el destino. Esc cancela.",
            plant.project.sensor(from).map(|s| s.tag.clone()).or_else(|| plant.project.equipment(from).map(|e| e.tag.clone())).unwrap_or_default()
        ),
        _ => "Clic en la etiqueta de un área o en una anotación para editarla aquí; doble clic edita su texto en el plano.".to_string(),
    };
    div()
        .id("panel-dibujo")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_4()
        .overflow_y_scroll()
        .child(div().text_xs().text_color(colors.fg_muted).child(hint))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(
                    Button::new(
                        "panel-senal",
                        if w.tool == Tool::Signal {
                            "Trazando señal…"
                        } else {
                            "Trazar señal en el plano"
                        },
                    )
                    .variant(if w.tool == Tool::Signal {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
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
                    Button::new("panel-areas-tab", "Áreas en pestaña")
                        .variant(ButtonVariant::Ghost)
                        .on_click(act(&this, |w| w.open_sheet(Sheet::Areas))),
                )
                .child(
                    Button::new("panel-hoja-tab", "Hoja y rótulo")
                        .variant(ButtonVariant::Ghost)
                        .on_click(act_cx(&this, |w, cx| w.open_page_setup(cx))),
                ),
        )
        .children(super::marks::mark_sections(w, plant, &this, cx))
        .children(super::areas::area_sections(w, plant, &this, cx))
}
