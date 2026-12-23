//! Módulos del proyecto (ADR 0016): en el asistente, conjuntos de arranque y casillas con las
//! dependencias resueltas al momento; en la configuración del proyecto abierto, una tarjeta por
//! módulo con su estado, lo que exige y el botón, que avisa qué más se enciende o se apaga.

use brew_core::modules::{self, MODULES, ModuleDef, ModuleId, ModuleSet, Preset, Tier};
use brew_core::{Command, EditCommand, Permission};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    forms::Checkbox,
    primitives::Tooltip,
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use crate::app::PlantWindow;

const TIERS: [Tier; 4] = [Tier::Core, Tier::Base, Tier::Analysis, Tier::Plant];

fn names(v: &[ModuleId]) -> String {
    v.iter().map(|m| m.name()).collect::<Vec<_>>().join(", ")
}

fn requires_line(d: &ModuleDef) -> String {
    match (d.requires.is_empty(), d.uses.is_empty()) {
        (true, true) => String::new(),
        (false, true) => format!("Exige: {}", names(d.requires)),
        (true, false) => format!("Usa si está: {}", names(d.uses)),
        (false, false) => format!(
            "Exige: {} · usa si está: {}",
            names(d.requires),
            names(d.uses)
        ),
    }
}

fn group(tier: Tier, rows: Vec<AnyElement>, cx: &App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_sm()
                .text_color(cx.theme().colors.fg_muted)
                .child(tier.label()),
        )
        .children(rows)
        .into_any_element()
}

/// Paso «Módulos» del asistente: sobre `np.modules` (la plantilla los puso al elegirla).
pub fn wizard(w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let active: ModuleSet = w
        .setup
        .np
        .modules
        .clone()
        .unwrap_or_else(|| Preset::All.modules());
    let presets = Preset::ALL.map(|p| {
        let this = this.clone();
        let button = Button::new(format!("preset-{p:?}"), p.label())
            .variant(if active == p.modules() {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Outline
            })
            .on_click(move |_, _, cx| {
                this.update(cx, |w, cx| {
                    w.setup.np.modules = Some(p.modules());
                    cx.notify();
                })
            });
        div()
            .id(format!("preset-tip-{p:?}"))
            .tooltip(Tooltip::text(p.help()))
            .child(button)
    });
    let tiers = TIERS.map(|tier| {
        let rows = MODULES
            .iter()
            .filter(|d| d.tier == tier)
            .map(|d| {
                let (id, on) = (d.id, active.contains(&d.id));
                let this = this.clone();
                let base = active.clone();
                // Lo que arrastra el clic, dicho antes de darlo.
                let extra = if on {
                    modules::dependents_of(&active, id)
                } else {
                    modules::needed_for(&active, id)
                };
                let note = match (on, extra.is_empty()) {
                    (_, true) => String::new(),
                    (false, false) => format!(" · enciende también: {}", names(&extra)),
                    (true, false) => format!(" · al quitarlo se apaga: {}", names(&extra)),
                };
                div()
                    .flex()
                    .flex_col()
                    .child(
                        Checkbox::new(format!("modulo-{id:?}"), on)
                            .label(d.name)
                            .disabled(id.is_core())
                            .on_change(move |v, _, cx| {
                                this.update(cx, |w, cx| {
                                    w.setup.np.modules = Some(if v {
                                        modules::enable(&base, id)
                                    } else {
                                        modules::disable(&base, id)
                                    });
                                    cx.notify();
                                })
                            }),
                    )
                    .child(
                        div()
                            .pl_6()
                            .text_xs()
                            .text_color(colors.fg_muted)
                            .child(format!("{} {}{note}", d.description, requires_line(d))),
                    )
                    .into_any_element()
            })
            .collect();
        group(tier, rows, cx)
    });
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(div().text_sm().text_color(colors.fg_muted).child(
            "Elige un conjunto o marca módulo por módulo. Lo que un módulo exige se \
                     enciende solo. Después se cambian en Configuración › Módulos; apagar no \
                     borra datos.",
        ))
        .child(div().flex().flex_wrap().gap_2().children(presets))
        .children(tiers)
        .into_any_element()
}

/// Sección «Módulos» de la configuración del proyecto abierto: cada cambio es un comando.
pub fn cards(w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let Ok(plant) = &w.plant else {
        return div().into_any_element();
    };
    let p = &plant.project;
    let can = plant.can(&w.user, Permission::ManageModules);
    let active: ModuleSet = ModuleId::all().filter(|m| p.module_on(*m)).collect();
    let tiers = TIERS.map(|tier| {
        let rows = MODULES
            .iter()
            .filter(|d| d.tier == tier)
            .map(|d| {
                let (id, on) = (d.id, active.contains(&d.id));
                let extra = if on {
                    modules::dependents_of(&active, id)
                } else {
                    modules::needed_for(&active, id)
                };
                let warn = match (on, extra.is_empty()) {
                    (_, true) => None,
                    (false, false) => Some(format!("Enciende también: {}", names(&extra))),
                    (true, false) => Some(format!("Apaga también: {}", names(&extra))),
                };
                let next = if on {
                    modules::disable(&active, id)
                } else {
                    modules::enable(&active, id)
                };
                let this = this.clone();
                let button = (!id.is_core()).then(|| {
                    Button::new(
                        format!("modulo-boton-{id:?}"),
                        if on { "Apagar" } else { "Encender" },
                    )
                    .variant(if on {
                        ButtonVariant::Outline
                    } else {
                        ButtonVariant::Primary
                    })
                    .disabled(!can)
                    .on_click(move |_, _, cx| {
                        let modules = next.clone();
                        this.update(cx, |w, cx| {
                            w.run(Command::Edit(EditCommand::SetModules { modules }));
                            cx.notify();
                        })
                    })
                });
                let (state, tone) = match (id.is_core(), on) {
                    (true, _) => ("Siempre activo", Tone::Neutral),
                    (false, true) => ("Encendido", Tone::Success),
                    (false, false) => ("Apagado", Tone::Neutral),
                };
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(div().text_sm().child(d.name))
                                    .child(Badge::new(state).tone(tone)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(colors.fg_muted)
                                    .child(d.description),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(colors.fg_muted)
                                    .child(requires_line(d)),
                            )
                            .children(
                                warn.map(|t| div().text_xs().text_color(colors.warning).child(t)),
                            ),
                    )
                    .children(button)
                    .into_any_element()
            })
            .collect();
        group(tier, rows, cx)
    });
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(div().text_sm().text_color(colors.fg_muted).child(if can {
            "Encender o apagar un módulo se aplica al momento y se deshace con Ctrl+Z. \
                     Apagar no borra datos: los oculta y deja de simularlos."
        } else {
            "Solo quien tiene «Administrar módulos» puede cambiarlos."
        }))
        .children(tiers)
        .into_any_element()
}
