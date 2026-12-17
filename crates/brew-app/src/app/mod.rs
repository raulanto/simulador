//! Ventana principal: estado de la sesión de edición y composición de las vistas.

mod actions;

use std::cell::Cell;
use std::rc::Rc;

use brew_core::{ElementId, Measurement, Plant, PortRef};
use ely_gpui_component::canvas::Viewport;
use ely_gpui_component::{primitives::FocusScope, theme::ActiveTheme, typography::Heading};
use gpui::{Context, FocusHandle, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::views;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Select,
    Measure,
}

/// Lo que hace el puntero ahora mismo sobre el plano.
#[derive(Debug, Clone, PartialEq)]
pub enum Gesture {
    Idle,
    /// Arrastre de un equipo; posiciones del puntero en píxeles de ventana.
    Dragging {
        id: ElementId,
        start: (f32, f32),
        now: (f32, f32),
    },
    /// Se eligió una salida; falta la entrada.
    Wiring {
        from: PortRef,
    },
}

pub struct PlantWindow {
    pub focus: FocusHandle,
    pub path: String,
    pub plant: Result<Plant, String>,
    pub viewport: Viewport,
    /// Tamaño del plano en píxeles, medido al pintar.
    pub canvas_size: Rc<Cell<(f32, f32)>>,
    fitted: bool,
    pub selected: Option<ElementId>,
    pub tool: Tool,
    pub gesture: Gesture,
    pub measure_from: Option<ElementId>,
    /// Última medición: etiquetas de los dos equipos y el resultado.
    pub measurement: Option<(String, String, Measurement)>,
    pub status: Option<String>,
}

impl PlantWindow {
    pub fn new(
        path: String,
        plant: Result<Plant, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            focus,
            path,
            plant,
            viewport: Viewport::new(0.0, 0.0, 0.2),
            canvas_size: Rc::default(),
            fitted: false,
            selected: None,
            tool: Tool::Select,
            gesture: Gesture::Idle,
            measure_from: None,
            measurement: None,
            status: None,
        }
    }
}

impl Render for PlantWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.fitted && self.canvas_size.get().0 > 0.0 {
            self.fit();
            self.fitted = true;
        }
        let this = cx.entity();
        let colors = cx.theme().colors.clone();
        let root = FocusScope::new(&self.focus)
            .root()
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.bg)
            .text_color(colors.fg);
        let Ok(plant) = &self.plant else {
            let msg = self.plant.as_ref().err().cloned().unwrap_or_default();
            return root
                .p_6()
                .gap_4()
                .child(Heading::h2("No se pudo abrir el proyecto"))
                .child(msg);
        };
        let side = |w: f32| {
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(w))
                .min_h_0()
                .p_3()
                .gap_2()
                .border_color(colors.border)
        };
        root.child(views::toolbar(self, plant, this.clone(), cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .border_t_1()
                    .border_color(colors.border)
                    .child(side(210.0).border_r_1().child(views::catalog(this.clone())))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .child(views::plant_canvas(self, plant, this.clone(), cx)),
                    )
                    .child(side(340.0).border_l_1().child(views::inspector(
                        self,
                        plant,
                        this.clone(),
                        cx,
                    ))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .h(px(190.0))
                    .p_3()
                    .gap_2()
                    .border_t_1()
                    .border_color(colors.border)
                    .child(Heading::h4("Bitácora general"))
                    .child(views::event_log(
                        "bitacora-general",
                        plant.log().all().iter(),
                    )),
            )
    }
}
