//! Lo que pinta el recorrido de primer uso (`app/guide.rs`): el estado vacío común de toda la
//! app (icono, título, una frase y un botón), el aviso de las pestañas de resultados y la
//! tarjeta «Primeros pasos» del panel Proyecto.

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    feedback::EmptyState,
    primitives::{Icon, IconName},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, SharedString, Styled, div};

use super::act_cx;
use crate::app::PlantWindow;
use crate::app::guide::{self, Facts, Fix};
use crate::app::store_form::Sheet;

/// Estado vacío común: qué se verá, qué falta y, si hay, el botón que lo resuelve.
pub fn empty(
    id: impl Into<SharedString>,
    icon: IconName,
    title: impl Into<SharedString>,
    body: impl Into<SharedString>,
    action: Option<AnyElement>,
) -> AnyElement {
    let id: SharedString = id.into();
    let mut e = EmptyState::new(id, icon, title).body(body);
    if let Some(a) = action {
        e = e.action(a);
    }
    e.into_any_element()
}

/// Estado vacío corto de una sección: solo icono y la frase de qué falta.
pub fn none(text: &'static str) -> AnyElement {
    EmptyState::new(text, IconName::Inbox, text).into_any_element()
}

/// Aviso de una pestaña cuyo módulo se apagó: sus datos siguen, con botón para encenderlo.
pub fn module_off(
    plant: &Plant,
    m: brew_core::modules::ModuleId,
    this: &Entity<PlantWindow>,
) -> AnyElement {
    use brew_core::modules::{self, ModuleId, ModuleSet};
    let p = &plant.project;
    let active: ModuleSet = ModuleId::all().filter(|x| p.module_on(*x)).collect();
    let next = modules::enable(&active, m);
    let also: Vec<&str> = modules::needed_for(&active, m)
        .into_iter()
        .map(|x| x.name())
        .collect();
    let body = if also.is_empty() {
        "Sus datos se conservan. Enciéndelo para verlo y simularlo otra vez.".to_string()
    } else {
        format!(
            "Sus datos se conservan. Al encenderlo se encienden también: {}.",
            also.join(", ")
        )
    };
    let button = Button::new("modulo-apagado-encender", "Encender módulo")
        .variant(ButtonVariant::Primary)
        .on_click(act_cx(this, move |w, _| {
            w.run(brew_core::Command::Edit(
                brew_core::EditCommand::SetModules {
                    modules: next.clone(),
                },
            ))
        }))
        .into_any_element();
    empty(
        "modulo-apagado",
        IconName::Info,
        format!("Módulo apagado: {}", m.name()),
        body,
        Some(button),
    )
}

/// Botón primario que aplica un `Fix`.
pub fn fix_button(
    id: impl Into<SharedString>,
    label: &'static str,
    fix: Fix,
    this: &Entity<PlantWindow>,
) -> AnyElement {
    let id: SharedString = id.into();
    Button::new(id, label)
        .variant(ButtonVariant::Primary)
        .on_click(act_cx(this, move |w, cx| w.apply_fix(fix, cx)))
        .into_any_element()
}

/// Aviso arriba de una pestaña de resultados, si falta correr o configurar algo.
pub fn notice(
    w: &PlantWindow,
    plant: &Plant,
    sheet: Sheet,
    this: &Entity<PlantWindow>,
) -> Option<AnyElement> {
    let n = guide::notice(sheet, &Facts::of(w, plant))?;
    let id = format!("{}-aviso", sheet.id());
    let action = n
        .fix
        .map(|(fix, label)| fix_button(format!("{id}-boton"), label, fix, this));
    Some(empty(id, sheet.icon(), n.title, n.body, action))
}

/// Tarjeta «Primeros pasos» con avance; oculta, solo el botón para volver a mostrarla.
pub fn first_steps(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    if w.steps.hidden {
        return Button::new("pasos-mostrar", "Mostrar primeros pasos")
            .icon(IconName::ListChecks)
            .variant(ButtonVariant::Ghost)
            .on_click(act_cx(this, |w, _| w.steps.hidden = false))
            .into_any_element();
    }
    let steps = guide::first_steps(&Facts::of(w, plant));
    let (done, total) = (steps.iter().filter(|s| s.done).count(), steps.len());
    let rows = steps.into_iter().enumerate().map(|(i, s)| {
        let (icon, tone) = if s.done {
            (IconName::CircleCheck, colors.success)
        } else {
            (IconName::Circle, colors.fg_muted)
        };
        div()
            .flex()
            .items_start()
            .gap_2()
            .child(Icon::new(icon).color(tone))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_sm().child(s.label))
                    .child(div().text_xs().text_color(colors.fg_muted).child(s.hint)),
            )
            .children((!s.done).then(|| {
                let fix = s.fix;
                Button::new(format!("paso-{i}"), s.action)
                    .variant(ButtonVariant::Outline)
                    .on_click(act_cx(this, move |w, cx| w.apply_fix(fix, cx)))
            }))
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_md()
        .border_1()
        .border_color(colors.border)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().text_sm().child("Primeros pasos"))
                .child(
                    div()
                        .text_xs()
                        .text_color(colors.fg_muted)
                        .child(format!("{done} de {total}")),
                )
                .child(
                    IconButton::new("pasos-ocultar", IconName::X)
                        .variant(ButtonVariant::Ghost)
                        .tooltip("Ocultar; vuelve con el icono de la barra o aquí mismo")
                        .on_click(act_cx(this, |w, _| w.steps.hidden = true)),
                ),
        )
        .children(rows)
        .into_any_element()
}
