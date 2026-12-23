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
use crate::views::{self, act};

/// Ancho o alto de la franja de un panel cerrado.
const STRIP: f32 = 36.0;

impl Render for PlantWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vp = window.viewport_size();
        self.window_px = (f32::from(vp.width), f32::from(vp.height));
        self.ensure_fields(window, cx);
        self.ensure_store_form(window, cx);
        self.apply_prefs(window, cx);
        if self.setup.fill {
            self.setup.fill = false;
            self.put_texts(cx);
        }
        let (keys, focus) = (cx.entity(), self.focus.clone());
        // Atajos del plano, solo con el foco en la ventana (no en un campo de texto).
        div()
            .size_full()
            .on_key_down(move |ev: &gpui::KeyDownEvent, window, cx| {
                if !focus.is_focused(window) {
                    return;
                }
                keys.update(cx, |w, cx| {
                    if w.key(&ev.keystroke, cx) {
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
        self.track_dirty(cx);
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
        let dialog = views::home_dialog(self, this.clone(), cx);
        match self.screen {
            super::Screen::Welcome if self.db.is_some() && self.splash => {
                return root.child(views::splash(self, this.clone(), cx));
            }
            super::Screen::Welcome if self.db.is_some() => {
                // El inicio dibuja su propia barra de título, transparente sobre el fondo.
                return root
                    .child(views::home(self, this.clone(), cx))
                    .children(dialog);
            }
            super::Screen::Preferences => {
                return root
                    .child(views::app_title_bar())
                    .child(views::prefs::prefs(self, this.clone(), cx));
            }
            super::Screen::Setup => {
                return root.child(views::app_title_bar()).child(views::setup(
                    self,
                    this.clone(),
                    cx,
                ));
            }
            _ => {}
        }
        let root = root.children(dialog);
        let Ok(plant) = &self.plant else {
            let msg = self.plant.as_ref().err().cloned().unwrap_or_default();
            return root.child(views::app_title_bar()).child(
                div()
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(Heading::h2("No se pudo abrir el proyecto"))
                    .child(msg),
            );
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
        // La barra de actividad queda siempre; el panel solo con una sección abierta.
        let rail = div()
            .id("barra-actividad")
            .flex_none()
            .min_h_0()
            .border_r_1()
            .border_color(colors.border)
            .child(views::activity_bar(self, plant, this.clone(), cx));
        let left = self.show_side.then(|| {
            side(resize::size(self, Panel::Side)).child(views::side_panel(
                self,
                plant,
                this.clone(),
                cx,
            ))
        });
        let right = self.show_inspector.then(|| {
            side(resize::size(self, Panel::Inspector)).child(views::right_panel(
                self,
                plant,
                this.clone(),
                cx,
            ))
        });
        // Barra de iconos derecha: siempre a la vista; elige qué muestra el panel derecho.
        let right_rail = div()
            .id("barra-actividad-derecha")
            .flex_none()
            .min_h_0()
            .border_l_1()
            .border_color(colors.border)
            .child(views::right_bar(self, plant, this.clone(), cx));
        // Pestaña activa: el plano (None) o la página de un documento.
        let page = views::document_page(self, plant, this.clone(), cx);
        let center = match page {
            Some(page) => div().flex_1().min_h_0().child(page),
            None => div()
                .relative()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .child(views::plant_canvas(self, plant, this.clone(), cx))
                .children(views::canvas_controls(self, plant, this.clone(), cx)),
        };
        let (show_side, show_inspector, show_bottom) =
            (self.show_side, self.show_inspector, self.show_bottom);
        let full = self.dock.max;
        root.child(views::toolbar(self, plant, this.clone(), cx))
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
                            .when(show_bottom && full, |d| d.hidden())
                            .border_t_1()
                            .border_color(colors.border)
                            .child(rail)
                            .children(left)
                            .when(show_side, |row| {
                                row.child(resize::handle(Panel::Side, self, cx))
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(views::document_tabs(self, this.clone()))
                                    .child(center),
                            )
                            .when(show_inspector, |row| {
                                row.child(resize::handle(Panel::Inspector, self, cx))
                            })
                            .children(right)
                            .child(right_rail),
                    )
                    .when(show_bottom && !full, |col| {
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
        let full = self.dock.max;
        bar.when(!full, |b| b.h(resize::size(self, Panel::Bottom)))
            .when(full, |b| b.flex_1())
            .min_h_0()
            .child(views::dock(self, plant, this, cx))
            .into_any_element()
    }
}
