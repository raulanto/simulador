//! Composición de la ventana: barra superior, barra de etapas, el plano en el centro con sus
//! controles flotantes, y tres paneles que se cierran a una franja delgada con su botón para abrir.

use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::{FocusScope, IconName},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use super::PlantWindow;
use crate::views::{self, Which, act};

const SIDE_W: f32 = 320.0;
const INSPECTOR_W: f32 = 340.0;
const BOTTOM_H: f32 = 210.0;
/// Ancho o alto de la franja de un panel cerrado.
const STRIP: f32 = 36.0;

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
            side(SIDE_W)
                .border_r_1()
                .child(views::side_panel(self, plant, this.clone(), cx))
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
            side(INSPECTOR_W)
                .border_l_1()
                .child(views::inspector(self, plant, this.clone(), cx))
        } else {
            strip(
                "abrir-der",
                IconName::PanelRight,
                "Mostrar el inspector",
                |w| w.show_inspector = true,
            )
            .border_l_1()
        };
        root.child(views::toolbar(self, plant, this.clone(), cx))
            .child(views::stage_bar(plant, this.clone(), cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .border_t_1()
                    .border_color(colors.border)
                    .child(left)
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .child(views::plant_canvas(self, plant, this.clone(), cx))
                            .children(views::canvas_controls(self, plant, this.clone(), cx)),
                    )
                    .child(right),
            )
            .child(self.bottom(plant, this, cx))
    }
}

impl PlantWindow {
    /// Alertas y bitácora general; cerrado, una franja con el conteo de alertas abiertas.
    fn bottom(
        &self,
        plant: &brew_core::Plant,
        this: gpui::Entity<Self>,
        cx: &Context<Self>,
    ) -> gpui::AnyElement {
        let colors = cx.theme().colors.clone();
        let bar = div()
            .flex()
            .flex_none()
            .border_t_1()
            .border_color(colors.border);
        if !self.show_bottom {
            let open = plant.alerts().open().count();
            return bar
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
        bar.h(px(BOTTOM_H))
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
