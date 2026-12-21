//! Franja de estado con pestañas a la izquierda (hoy «Proceso»), y botones para fijarla y
//! ocultarla. Sin fijar se compacta a una línea con la etapa y se abre al pasar el mouse o con
//! un clic. Oculta, se vuelve a mostrar con su botón de la barra de título.

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    forms::Choice,
    navigation::{TabPlacement, Tabs},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder,
};

use super::act;
use crate::app::PlantWindow;
use crate::app::strip::StripTab;

fn page(tab: StripTab, plant: &Plant, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    match tab {
        StripTab::Process => super::stage_bar(plant, this.clone(), cx).into_any_element(),
    }
}

fn line(tab: StripTab, plant: &Plant) -> String {
    match tab {
        StripTab::Process => super::stage_bar::summary(plant),
    }
}

pub fn status_strip(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> Option<AnyElement> {
    let s = &w.strip;
    if s.hidden {
        return None;
    }
    let colors = &cx.theme().colors;
    let buttons = div()
        .flex()
        .flex_none()
        .items_start()
        .gap_1()
        .child(
            IconButton::new(
                "franja-fijar",
                if s.pinned {
                    IconName::PinOff
                } else {
                    IconName::Pin
                },
            )
            .variant(if s.pinned {
                ButtonVariant::Subtle
            } else {
                ButtonVariant::Ghost
            })
            .tooltip(if s.pinned {
                "Dejar de fijar: se compacta a una línea y se abre al pasar el mouse"
            } else {
                "Fijar la franja: siempre abierta"
            })
            .on_click(act(&this, |w| {
                w.strip.pinned = !w.strip.pinned;
                w.strip.peek = false;
            })),
        )
        .child(
            IconButton::new("franja-ocultar", IconName::X)
                .variant(ButtonVariant::Ghost)
                .tooltip("Ocultar la franja (se vuelve a mostrar desde la barra)")
                .on_click(act(&this, |w| {
                    w.strip.hidden = true;
                    w.strip.peek = false;
                })),
        );
    let body = if s.expanded() {
        let set = this.clone();
        Tabs::new(
            "franja-pestanas",
            StripTab::ALL.map(|t| Choice::new(t.id(), t.label())),
            s.tab.id(),
        )
        .placement(TabPlacement::Left)
        .panel(page(s.tab, plant, &this, cx))
        .on_change(move |v, _, cx| {
            let Some(tab) = StripTab::from_id(v) else {
                return;
            };
            set.update(cx, |w, cx| {
                w.strip.tab = tab;
                cx.notify();
            })
        })
        .into_any_element()
    } else {
        div()
            .flex()
            .items_center()
            .gap_3()
            .text_sm()
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(s.tab.label()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(colors.fg_muted)
                    .child(line(s.tab, plant)),
            )
            .into_any_element()
    };
    let (hover, open) = (this.clone(), this.clone());
    Some(
        div()
            .id("franja")
            .flex()
            .items_start()
            .gap_2()
            .px_2()
            .py_1()
            .border_t_1()
            .border_color(colors.border)
            .when(!s.pinned, |d| {
                d.on_hover(move |on, _, cx| {
                    let on = *on;
                    hover.update(cx, |w, cx| {
                        if w.strip.peek != on {
                            w.strip.peek = on;
                            cx.notify();
                        }
                    })
                })
                .on_click(move |_, _, cx| {
                    open.update(cx, |w, cx| {
                        w.strip.peek = true;
                        cx.notify();
                    })
                })
            })
            .child(div().flex_1().min_w_0().child(body))
            .child(buttons)
            .into_any_element(),
    )
}
