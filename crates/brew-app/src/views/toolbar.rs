//! Barra superior: proyecto, guardar, deshacer, herramientas, zoom y escala.

use brew_core::{Command, Mode, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    canvas::ZoomControls,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::act;
use crate::app::{PlantWindow, Tool};
use crate::scale::format_length;

fn mode_label(mode: Mode) -> &'static str {
    match mode {
        Mode::Test => "modo prueba",
        Mode::Real => "modo real (sin hardware)",
    }
}

fn tool_button(
    this: &Entity<PlantWindow>,
    w: &PlantWindow,
    tool: Tool,
    label: &'static str,
) -> Button {
    let variant = if w.tool == tool {
        ButtonVariant::Primary
    } else {
        ButtonVariant::Secondary
    };
    Button::new(label, label)
        .variant(variant)
        .on_click(act(this, move |w| w.set_tool(tool)))
}

pub fn toolbar(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let history = plant.history();
    let (zoom_to, fit_to) = (this.clone(), this.clone());
    let scale = format!(
        "Escala: 100 px = {} · cuadrícula {}",
        format_length(crate::scale::mm_per_px(w.viewport.zoom) * 100.0),
        format_length(plant.grid.step_mm)
    );
    let note = w.measurement_text().or_else(|| w.status.clone());
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(format!(
            "{} · {}",
            plant.project.name,
            mode_label(plant.project.mode)
        )))
        .child(
            Button::new("guardar", "Guardar")
                .primary()
                .on_click(act(&this, |w| w.save())),
        )
        .child(
            Button::new("deshacer", "Deshacer")
                .disabled(!history.can_undo())
                .on_click(act(&this, |w| w.run(Command::Undo))),
        )
        .child(
            Button::new("rehacer", "Rehacer")
                .disabled(!history.can_redo())
                .on_click(act(&this, |w| w.run(Command::Redo))),
        )
        .child(tool_button(&this, w, Tool::Select, "Seleccionar"))
        .child(tool_button(&this, w, Tool::Measure, "Medir"))
        .child(
            ZoomControls::new("zoom", w.viewport.zoom)
                .on_zoom(move |z, _, cx| {
                    zoom_to.update(cx, |w, cx| {
                        w.set_zoom(z);
                        cx.notify();
                    })
                })
                .on_fit(move |_, cx| {
                    fit_to.update(cx, |w, cx| {
                        w.fit();
                        cx.notify();
                    })
                }),
        )
        .child(div().text_sm().text_color(colors.fg_muted).child(scale))
        .children(note.map(|n| div().text_sm().child(n)))
}
