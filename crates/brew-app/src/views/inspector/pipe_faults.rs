//! Sección «Problemas» de una tubería: avisos y errores de diseño de la línea, y los problemas
//! que se introducen en modo prueba (fuga, obstrucción, ensuciamiento, aire, ruptura,
//! congelamiento) con inicio y duración, y restablecer.

use brew_core::piping::check::{self, Level};
use brew_core::{Connection, Mode, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::Input,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::muted;
use crate::app::PlantWindow;
use crate::app::pipe_edit::{FAULT_DURATION, FAULT_START, FAULT_VALUE, FaultKind};
use crate::app::session::clock;
use crate::views::act_cx;
use crate::views::rules::menu;

pub fn problems(
    w: &PlantWindow,
    c: &Connection,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let design: Vec<_> = check::problems(&plant.project)
        .into_iter()
        .filter(|x| x.connection_id == c.id)
        .collect();
    let design_rows = design.iter().map(|x| {
        let (mark, color) = match x.level {
            Level::Error => ("✗", colors.danger),
            Level::Warning => ("⚠", colors.warning),
        };
        div()
            .text_sm()
            .text_color(color)
            .child(format!("{mark} {}", x.text))
    });
    let can = plant.can(&w.user, Permission::OperateEquipment) && plant.project.mode == Mode::Test;
    let current = c.fault.map(|f| {
        let end = f.duration_s.map_or("hasta restablecer".into(), |d| {
            format!("hasta t = {}", clock(f.start_s + d))
        });
        let on = if f.active(plant.sim_time_s) {
            "activo"
        } else {
            "programado"
        };
        format!(
            "{} · desde t = {} {end} · {on}",
            f.fault.label(),
            clock(f.start_s)
        )
    });
    let kind = w.form.pipe.fault;
    let input = |key| div().w_32().children(w.form.field(key).map(Input::new));
    let (set, clear) = (c.id.clone(), c.id.clone());
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().text_sm().font_weight(gpui::FontWeight::SEMIBOLD).child("De diseño"))
        .children(design_rows)
        .children(design.is_empty().then(|| muted("Sin problemas de diseño.", cx)))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child("Introducir un problema (modo prueba)"),
        )
        .child(div().text_sm().child(current.unwrap_or_else(|| "Ninguno.".into())))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .items_center()
                .child(menu(
                    "tub-falla-tipo",
                    format!("Problema: {}", kind.label()),
                    FaultKind::ALL.iter().map(|k| (*k, k.label().to_string())),
                    can,
                    this,
                    |w, k, _| w.form.pipe.fault = k,
                ))
                .children(kind.unit().map(|u| {
                    div()
                        .flex()
                        .gap_1()
                        .items_center()
                        .child(input(FAULT_VALUE))
                        .child(u)
                })),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .items_center()
                .child("Inicio (s)")
                .child(input(FAULT_START))
                .child("Duración (s)")
                .child(input(FAULT_DURATION)),
        )
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    Button::new(format!("tub-falla-{}", c.id), "Programar")
                        .variant(ButtonVariant::Primary)
                        .disabled(!can)
                        .on_click(act_cx(this, move |w, cx| w.set_pipe_fault(set.clone(), cx))),
                )
                .child(
                    Button::new(format!("tub-restablecer-{}", c.id), "Restablecer")
                        .variant(ButtonVariant::Outline)
                        .disabled(!can || c.fault.is_none())
                        .on_click(act_cx(this, move |w, _| w.clear_pipe_fault(clear.clone()))),
                ),
        )
        .child(muted(
            "Cada problema tiene su efecto en la simulación y deja eventos: merma por fuga, cavitación, golpe de ariete, ruptura (se sugiere paro de emergencia) y congelamiento.",
            cx,
        ))
        .into_any_element()
}
