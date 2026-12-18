//! Composición de la ventana: barra superior, barra de etapas, el plano en el centro con sus
//! controles flotantes, y tres paneles que se cierran a una franja delgada con su botón para abrir.

use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::{FocusScope, IconName},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, Styled, Window, div,
    prelude::FluentBuilder, px,
};

use super::PlantWindow;
use super::resize::{self, Panel};
use crate::views::{self, Which, act};

/// Ancho o alto de la franja de un panel cerrado.
const STRIP: f32 = 36.0;

impl Render for PlantWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (keys, focus) = (cx.entity(), self.focus.clone());
        // Atajos del plano, solo con el foco en la ventana (no en un campo de texto).
        div()
            .size_full()
            .on_key_down(move |ev: &gpui::KeyDownEvent, window, cx| {
                if !focus.is_focused(window) {
                    return;
                }
                keys.update(cx, |w, cx| {
                    if w.key(&ev.keystroke) {
                        cx.stop_propagation();
                        cx.notify();
                    }
                })
            })
            .child(self.compose(cx))
    }
}

impl PlantWindow {
    fn compose(&mut self, cx: &mut Context<Self>) -> FocusScope {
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
        let side = |w: gpui::Pixels| {
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(w)
                .min_h_0()
                .p_3()
                .gap_2()
                .border_color(colors.border)
        };
        let strip =
            |key: &'static str, icon: IconName, tip: &'static str, open: fn(&mut PlantWindow)| {
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(STRIP))
                    .items_center()
                    .py_2()
                    .border_color(colors.border)
                    .child(
                        IconButton::new(key, icon)
                            .variant(ButtonVariant::Ghost)
                            .tooltip(tip)
                            .on_click(act(&this, open)),
                    )
            };
        let left = if self.show_side {
            side(resize::size(self, Panel::Side)).child(views::side_panel(
                self,
                plant,
                this.clone(),
                cx,
            ))
        } else {
            strip(
                "abrir-izq",
                IconName::PanelLeft,
                "Mostrar el tablero, las secuencias y el catálogo",
                |w| w.show_side = true,
            )
            .border_r_1()
        };
        let right = if self.show_inspector {
            side(resize::size(self, Panel::Inspector)).child(views::inspector(
                self,
                plant,
                this.clone(),
                cx,
            ))
        } else {
            strip(
                "abrir-der",
                IconName::PanelRight,
                "Mostrar el inspector",
                |w| w.show_inspector = true,
            )
            .border_l_1()
        };
        let (show_side, show_inspector, show_bottom) =
            (self.show_side, self.show_inspector, self.show_bottom);
        root.child(views::toolbar(self, plant, this.clone(), cx))
            .child(views::stage_bar(plant, this.clone(), cx))
            .child(
                // Recibe el arrastre de cualquier asa de panel.
                div()
                    .id("zona-de-trabajo")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .on_drag_move(resize::on_drag_move(this.clone()))
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_h_0()
                            .border_t_1()
                            .border_color(colors.border)
                            .child(left)
                            .when(show_side, |row| {
                                row.child(resize::handle(Panel::Side, self, cx))
                            })
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .child(views::plant_canvas(self, plant, this.clone(), cx))
                                    .children(views::canvas_controls(
                                        self,
                                        plant,
                                        this.clone(),
                                        cx,
                                    )),
                            )
                            .when(show_inspector, |row| {
                                row.child(resize::handle(Panel::Inspector, self, cx))
                            })
                            .child(right),
                    )
                    .when(show_bottom, |col| {
                        col.child(resize::handle(Panel::Bottom, self, cx))
                    })
                    .child(self.bottom(plant, this, cx)),
            )
    }

    /// Alertas y bitácora general; cerrado, una franja con el conteo de alertas abiertas.
    fn bottom(
        &self,
        plant: &brew_core::Plant,
        this: gpui::Entity<Self>,
        cx: &Context<Self>,
    ) -> gpui::AnyElement {
        let colors = cx.theme().colors.clone();
        let bar = div().flex().flex_none().border_color(colors.border);
        if !self.show_bottom {
            let open = plant.alerts().open().count();
            return bar
                .border_t_1()
                .h(px(STRIP))
                .items_center()
                .gap_2()
                .px_2()
                .child(
                    IconButton::new("abrir-abajo", IconName::PanelBottom)
                        .variant(ButtonVariant::Ghost)
                        .tooltip("Mostrar alertas y bitácora")
                        .on_click(act(&this, |w| w.show_bottom = true)),
                )
                .child(div().text_sm().text_color(colors.fg_muted).child(format!(
                    "Alertas: {open} abiertas · bitácora: {} registros",
                    plant.log().all().len()
                )))
                .into_any_element();
        }
        let column = || {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .p_3()
                .gap_2()
        };
        bar.h(resize::size(self, Panel::Bottom))
            .child(
                column()
                    .border_r_1()
                    .border_color(colors.border)
                    .child(views::alerts(plant, this.clone(), cx)),
            )
            .child(
                column().child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h_0()
                        .gap_2()
                        .child(views::console(
                            Which::General,
                            "Bitácora general".into(),
                            self.general_log,
                            plant,
                            plant.log().all().iter(),
                            this.clone(),
                            cx,
                        ))
                        .child(
                            IconButton::new("cerrar-abajo", IconName::X)
                                .variant(ButtonVariant::Ghost)
                                .tooltip("Ocultar alertas y bitácora")
                                .on_click(act(&this, |w| w.show_bottom = false)),
                        ),
                ),
            )
            .into_any_element()
    }
}
