//! Composición de la ventana: barras arriba, paneles a los lados del plano y abajo alertas y bitácora.

use ely_gpui_component::{primitives::FocusScope, theme::ActiveTheme, typography::Heading};
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use super::PlantWindow;
use crate::views;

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
        let bottom = || div().flex().flex_col().flex_1().min_w_0().p_3().gap_2();
        root.child(views::toolbar(self, plant, this.clone(), cx))
            .child(views::sim_bar(self, plant, this.clone(), cx))
            .child(views::stage_bar(plant, this.clone(), cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .border_t_1()
                    .border_color(colors.border)
                    .child(side(320.0).border_r_1().child(views::side_panel(
                        self,
                        plant,
                        this.clone(),
                        cx,
                    )))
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
                    .flex_none()
                    .h(px(200.0))
                    .border_t_1()
                    .border_color(colors.border)
                    .child(
                        bottom()
                            .border_r_1()
                            .border_color(colors.border)
                            .child(views::alerts(plant, this.clone(), cx)),
                    )
                    .child(bottom().child(Heading::h4("Bitácora general")).child(
                        views::event_log("bitacora-general", plant.log().all().iter()),
                    )),
            )
    }
}
