//! Asistente «Nuevo proyecto» (`Wizard` de Ely, paso a paso con Atrás y Siguiente) y la
//! configuración del proyecto abierto (las mismas secciones en `Tabs`). Validar es del dominio
//! (`brew_core::setup`); aquí solo se muestra lo que falta.

mod fields;
mod general;
mod people;
mod pick;
mod store;
mod summary;

use brew_core::setup::Step;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::Choice,
    navigation::{Tabs, Wizard},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::app::PlantWindow;
use crate::views::act_cx;

fn page(step: Step, w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    match step {
        Step::General => general::general(w, this, cx).into_any_element(),
        Step::Template => pick::template(w, this, cx).into_any_element(),
        Step::Simulation => general::simulation(w, this, cx).into_any_element(),
        Step::Plan => general::plan(w, this).into_any_element(),
        Step::Catalog => pick::catalog(w, this, cx).into_any_element(),
        Step::Store => store::store(w, this).into_any_element(),
        Step::Users => people::users(w, this, cx).into_any_element(),
        Step::Alerts => store::alerts(w, this).into_any_element(),
        Step::Summary => summary::summary(w, cx).into_any_element(),
    }
}

/// Lo que impidió avanzar, arriba del paso.
fn errors(w: &PlantWindow, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(w.setup.errors.iter().map(|(_, text)| {
            div()
                .text_sm()
                .text_color(colors.danger)
                .child(format!("• {text}"))
        }))
}

/// Pestañas de la configuración de un proyecto existente. Plantilla, catálogo y usuarios se
/// editan en sus paneles del editor.
const TABS: [Step; 5] = [
    Step::General,
    Step::Simulation,
    Step::Plan,
    Step::Store,
    Step::Alerts,
];

pub fn setup(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let s = &w.setup;
    let body = if s.editing {
        let current = TABS
            .iter()
            .find(|t| t.label() == s.tab)
            .copied()
            .unwrap_or(Step::General);
        let tabs = Tabs::new(
            "config-pestanas",
            TABS.iter().map(|t| Choice::new(t.label(), t.label())),
            current.label(),
        )
        .panel(
            div()
                .pt_4()
                .flex()
                .flex_col()
                .gap_3()
                .child(errors(w, cx))
                .child(page(current, w, &this, cx)),
        )
        .on_change({
            let this = this.clone();
            move |v, _, cx| {
                let v = v.to_string();
                this.update(cx, |w, cx| {
                    w.take_texts(cx);
                    w.setup.tab = v;
                    cx.notify();
                })
            }
        });
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .child(Heading::h2(format!("Configuración de «{}»", s.np.name))),
                    )
                    .child(crate::views::theme_toggle(cx)),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(colors.warning)
                    .child("Cambiar la semilla, el paso o la velocidad reinicia la simulación al guardar. La cuadrícula nueva aplica a lo que muevas desde ahora; lo ya colocado no se mueve."),
            )
            .child(tabs)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("config-guardar", "Guardar configuración")
                            .variant(ButtonVariant::Primary)
                            .on_click(act_cx(&this, |w, cx| w.save_settings(cx))),
                    )
                    .child(
                        Button::new("config-cancelar", "Cancelar")
                            .variant(ButtonVariant::Ghost)
                            .on_click(act_cx(&this, |w, _| w.screen = w.setup.back)),
                    ),
            )
    } else {
        let step = Step::ALL.get(s.step).copied().unwrap_or(Step::General);
        let wizard = Wizard::new(
            "asistente",
            Step::ALL.iter().map(|s| Choice::new(s.label(), s.label())),
            s.step,
            {
                let this = this.clone();
                move |to, _, cx| {
                    this.update(cx, |w, cx| {
                        w.setup_step(to, cx);
                        cx.notify();
                    })
                }
            },
            {
                let this = this.clone();
                move |_, cx| {
                    this.update(cx, |w, cx| {
                        w.finish_wizard(cx);
                        cx.notify();
                    })
                }
            },
        )
        .content(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(Heading::h4(step.label()))
                .child(errors(w, cx))
                .child(page(step, w, &this, cx)),
        );
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(div().flex_1().child(Heading::h2("Nuevo proyecto")))
                    .child(crate::views::theme_toggle(cx))
                    .child(
                        Button::new("asistente-cancelar", "Cancelar")
                            .variant(ButtonVariant::Ghost)
                            .on_click(act_cx(&this, |w, _| w.screen = w.setup.back)),
                    ),
            )
            .child(wizard)
    };
    div()
        .id("asistente-scroll")
        .size_full()
        .overflow_y_scroll()
        .flex()
        .justify_center()
        .child(div().w_full().max_w(px(980.0)).p_8().child(body))
}
