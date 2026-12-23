//! Asistente «Nuevo proyecto» (`Steps` de Ely con botones propios Atrás, Siguiente y Crear, porque
//! los del `Wizard` de Ely vienen en inglés) y la
//! configuración del proyecto abierto (las mismas secciones en `Tabs`, en su pestaña de documento). Validar es del dominio
//! (`brew_core::setup`); aquí solo se muestra lo que falta.

mod fields;
mod general;
mod history;
mod modules;
mod people;
mod pick;
mod store;
mod summary;

use brew_core::setup::Step;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::Choice,
    layout::ScrollArea,
    navigation::{Steps, Tabs},
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::views::act_cx;

fn page(step: Step, w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    match step {
        Step::General => general::general(w, this, cx).into_any_element(),
        Step::Template => pick::template(w, this, cx).into_any_element(),
        // En el asistente se eligen; con el proyecto abierto, cada cambio es un comando.
        Step::Modules if w.screen == crate::app::Screen::Setup => modules::wizard(w, this, cx),
        Step::Modules => modules::cards(w, this, cx),
        Step::Simulation => div()
            .flex()
            .flex_col()
            .gap_4()
            .child(general::simulation(w, this, cx))
            .child(history::history(w, this, cx))
            .into_any_element(),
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
const TABS: [Step; 6] = [
    Step::General,
    Step::Modules,
    Step::Simulation,
    Step::Plan,
    Step::Store,
    Step::Alerts,
];

/// Lo que vale para toda la app (como la pantalla de bienvenida) se movió a su propia
/// configuración: aquí queda el enlace.
fn app_link(this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .text_sm()
        .text_color(cx.theme().colors.fg_muted)
        .child("Tema, pantalla de bienvenida, carpeta de exportación y respaldos valen para todos los proyectos:")
        .child(
            Button::new("config-ir-app", "Configuración de la aplicación")
                .variant(ButtonVariant::Ghost)
                .on_click(act_cx(this, |w, _| w.open_prefs())),
        )
}

/// Configuración del proyecto abierto como pestaña de documento, sin perder la barra ni los
/// paneles: las mismas secciones en `Tabs`, el aviso de qué reinicia la simulación y el pie
/// con Cancelar (cierra la pestaña) y Guardar configuración.
pub fn settings_sheet(w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let s = &w.setup;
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
            .child(page(current, w, this, cx)),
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
    let warning = div()
        .text_sm()
        .text_color(colors.warning)
        .child("Cambiar la semilla, el paso o la velocidad reinicia la simulación al guardar. La cuadrícula nueva aplica a lo que muevas desde ahora; lo ya colocado no se mueve.");
    crate::views::form::sheet(
        "config",
        format!("Configuración del proyecto «{}»", s.np.name),
        "General, módulos, simulación, plano, almacén y lotes, y alertas del proyecto abierto",
        vec![
            warning.into_any_element(),
            app_link(this, cx).into_any_element(),
            tabs.into_any_element(),
        ],
        crate::views::form::Submit {
            label: "Guardar configuración",
            run: |w, cx| w.save_settings(cx),
            allowed: true,
            blocked: None,
            notice: s.errors.first().map(|(_, t)| t.clone()),
            extra: vec![],
        },
        this,
        cx,
    )
}

/// Asistente «Nuevo proyecto», a pantalla completa desde el inicio (aún no hay proyecto abierto).
pub fn setup(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let s = &w.setup;
    let body = {
        let step = Step::ALL.get(s.step).copied().unwrap_or(Step::General);
        let (current, last) = (s.step, Step::ALL.len() - 1);
        let go = |to: usize| {
            let this = this.clone();
            move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut App| {
                this.update(cx, |w, cx| {
                    w.setup_step(to, cx);
                    cx.notify();
                })
            }
        };
        let jump = this.clone();
        let finish = this.clone();
        let steps = Steps::new(
            "asistente-pasos",
            Step::ALL.iter().map(|s| Choice::new(s.label(), s.label())),
            current,
        )
        .on_select(move |to, _, cx| {
            jump.update(cx, |w, cx| {
                w.setup_step(to, cx);
                cx.notify();
            })
        });
        let buttons = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                Button::new("asistente-atras", "Atrás")
                    .variant(ButtonVariant::Ghost)
                    .disabled(current == 0)
                    .on_click(go(current.saturating_sub(1))),
            )
            .child(if current == last {
                Button::new("asistente-crear", "Crear proyecto")
                    .variant(ButtonVariant::Primary)
                    .on_click(move |_, _, cx| {
                        finish.update(cx, |w, cx| {
                            w.finish_wizard(cx);
                            cx.notify();
                        })
                    })
            } else {
                Button::new("asistente-siguiente", "Siguiente")
                    .variant(ButtonVariant::Primary)
                    .on_click(go(current + 1))
            });
        let header = div()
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
            .child(steps);
        let content = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Heading::h4(step.label()))
            .child(errors(w, cx))
            .child(page(step, w, &this, cx));
        (header, content, buttons)
    };
    let (header, content, buttons) = body;
    // Ancho de lectura centrado, igual en las tres franjas.
    let column = || div().w_full().max_w(px(980.0)).mx_auto().px_8();
    let border = cx.theme().colors.border;
    // Encabezado y botones fijos; solo el paso se desplaza (con barra visible al usarla).
    // `flex_1` + `min_h_0`: sin eso el asistente mide lo que su contenido y nada se desplaza.
    div()
        .flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .child(column().flex_none().pt_6().pb_4().child(header))
        .child(
            ScrollArea::new("asistente-scroll")
                .vertical()
                .shadows()
                .flex_1()
                .min_h_0()
                .child(column().py_4().child(content)),
        )
        .child(
            div()
                .flex_none()
                .border_t_1()
                .border_color(border)
                .child(column().py_3().child(buttons)),
        )
}
