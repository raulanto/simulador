//! Inspector del nodo elegido: clase, texto, acciones sobre equipos, condiciones con su sensor,
//! comparador y valor (en su unidad y rango), tiempo máximo, qué hacer si falla, a dónde sigue
//! por «Sí» y por «No», y la nota. Cada cambio guarda la secuencia con `SetSequence`.

use brew_core::{ElementId, Plant, Sequence, Step, StepKind};
use ely_gpui_component::{
    buttons::IconButton,
    forms::{Choice, Select},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder,
};

use super::{layout, on, params};
use crate::app::sequence_window::SequenceWindow;

pub fn section(title: &'static str, cx: &App) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .pt_2()
        .border_t_1()
        .border_color(cx.theme().colors.border)
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(title),
        )
}

pub fn row() -> gpui::Div {
    div().flex().items_center().gap_1()
}

/// Cambia el paso `id` al recibir un valor de un control.
pub(super) fn set<T: 'static>(
    this: &Entity<SequenceWindow>,
    id: &ElementId,
    f: impl Fn(&mut Step, T) + Clone + 'static,
) -> impl Fn(T, &mut gpui::Window, &mut App) + 'static {
    let (this, id) = (this.clone(), id.clone());
    move |v, _, cx| {
        let (id, f) = (id.clone(), f.clone());
        this.update(
            cx,
            |w: &mut SequenceWindow, cx: &mut Context<SequenceWindow>| {
                w.change_step(id, cx, move |s| f(s, v));
                cx.notify();
            },
        )
    }
}

/// Elige por la clave de la opción (un `SharedString`).
pub(super) fn pick(
    this: &Entity<SequenceWindow>,
    id: &ElementId,
    f: impl Fn(&mut Step, String) + Clone + 'static,
) -> impl Fn(&gpui::SharedString, &mut gpui::Window, &mut App) + 'static {
    let inner = set(this, id, f);
    move |v: &gpui::SharedString, window, cx| inner(v.to_string(), window, cx)
}

pub fn inspector(
    w: &SequenceWindow,
    plant: &Plant,
    seq: &Sequence,
    locked: bool,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let panel = div()
        .id("inspector-nodo")
        .flex()
        .flex_col()
        .flex_none()
        .w_96()
        .h_full()
        .p_3()
        .gap_2()
        .overflow_y_scroll()
        .border_l_1()
        .border_color(colors.border);
    let step = w
        .node
        .as_ref()
        .and_then(|n| seq.index_of(n))
        .map(|i| (i, &seq.steps[i]));
    let Some((i, step)) = step else {
        return panel
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(seq.name.clone()),
            )
            .child(div().text_sm().text_color(colors.fg_muted).child(format!(
                "{} nodos. Elige uno en el diagrama para editarlo o agrega uno desde la paleta.",
                seq.steps.len()
            )));
    };
    if locked {
        return panel
            .child(
                row()
                    .child(ely_gpui_component::primitives::Icon::new(IconName::Lock))
                    .child("En marcha: solo lectura"),
            )
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(step.label.clone()),
            )
            .children(
                summary(plant, step)
                    .into_iter()
                    .map(|t| div().text_sm().child(t)),
            );
    }
    let id = step.id.clone();
    let kind = Select::new(
        "clase",
        StepKind::all()
            .map(|k| Choice::new(format!("{k:?}"), k.label()))
            .collect::<Vec<_>>(),
    )
    .selected(format!("{:?}", step.kind))
    .on_change(pick(this, &id, |s, v| {
        if let Some(k) = StepKind::all().find(|k| format!("{k:?}") == v) {
            s.kind = k;
            if s.params == brew_core::StepParams::default() {
                s.params = super::arena::defaults(k);
            }
        }
    }));
    let remove = IconButton::new("quitar-nodo", IconName::Trash2)
        .tooltip("Borrar el nodo (Supr)")
        .on_click(on(this, |w, cx| w.remove_node(cx)));
    panel
        .child(row().child(div().flex_1().child(kind)).child(remove))
        .child(w.label.clone())
        .children(issues(seq, i, plant, cx))
        .child(super::arena::fields(plant, seq, step, this, cx))
        .child(super::value::value_class(step, this, cx))
        .when(step.kind.acts() || !step.actions.is_empty(), |p| {
            p.child(super::actions::actions(plant, step, this, cx))
        })
        .child(super::actions::conditions(plant, step, this, cx))
        .child(super::exits::failure(seq, step, this, cx))
        .child(params::params(plant, step, this, cx))
        .child(section("Nota", cx).child(w.note.clone()))
}

fn issues(seq: &Sequence, i: usize, plant: &Plant, cx: &App) -> Vec<AnyElement> {
    let mut out: Vec<AnyElement> = seq
        .step_issues(i, &plant.project)
        .into_iter()
        .map(|t| {
            div()
                .text_sm()
                .text_color(cx.theme().colors.warning)
                .child(format!("⚠ {t}"))
                .into_any_element()
        })
        .collect();
    if layout::implicit(seq, i) {
        out.push(
            div()
                .text_xs()
                .child("Sigue al de abajo en la lista (archivo viejo)")
                .into_any_element(),
        );
    }
    out
}

/// Texto de lo que hace el paso, para el modo de solo lectura.
fn summary(plant: &Plant, step: &Step) -> Vec<String> {
    let tag = |id: &ElementId| {
        plant
            .project
            .equipment(id)
            .map_or(id.0.clone(), |e| e.tag.clone())
    };
    let mut out: Vec<String> = step
        .actions
        .iter()
        .map(|a| {
            format!(
                "{} {}",
                if a.turn_on { "Encender" } else { "Apagar" },
                tag(&a.equipment_id)
            )
        })
        .collect();
    out.extend(
        step.advance
            .iter()
            .map(|c| format!("Si: {}", c.describe(&plant.project))),
    );
    if step.timeout_s > 0.0 {
        out.push(format!(
            "Máximo {:.0} s · si falla: {}",
            step.timeout_s,
            step.on_fail.label()
        ));
    }
    out
}
