//! Vista principal: encabezado del proyecto, lista de equipos y bitácora general.

use brew_core::{Mode, Plant};
use ely_gpui_component::{primitives::FocusScope, theme::ActiveTheme, typography::Heading};
use gpui::{Context, FocusHandle, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::views::{equipment_list, event_log};

pub struct PlantWindow {
    focus: FocusHandle,
    plant: Result<Plant, String>,
}

impl PlantWindow {
    pub fn new(plant: Result<Plant, String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self { focus, plant }
    }
}

fn mode_label(mode: Mode) -> &'static str {
    match mode {
        Mode::Test => "prueba",
        Mode::Real => "real (sin hardware)",
    }
}

/// Columna con título.
fn section(title: &'static str, body: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .min_h_0()
        .child(Heading::h3(title))
        .child(body)
}

impl Render for PlantWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = &cx.theme().colors;
        let root = FocusScope::new(&self.focus)
            .root()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .bg(colors.bg)
            .text_color(colors.fg);
        match &self.plant {
            Err(msg) => root
                .child(Heading::h2("No se pudo abrir el proyecto"))
                .child(msg.clone()),
            Ok(plant) => root
                .child(Heading::h2(format!(
                    "{} · modo {}",
                    plant.project.name,
                    mode_label(plant.project.mode)
                )))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .gap_6()
                        .min_h_0()
                        .child(section("Equipos", equipment_list(plant)))
                        .child(section("Bitácora general", event_log(plant)).flex_1()),
                ),
        }
    }
}
