//! Editor de secuencias (su propia ventana): pestañas de secuencias y controles de marcha
//! arriba, paleta de nodos a la izquierda, el diagrama al centro y el inspector del nodo a la
//! derecha.

mod actions;
mod condition;
mod diagram;
mod exits;
mod floating;
pub mod layout;
mod node;
mod params;

use brew_core::{Command, Plant, RunStatus, Sequence, StepKind};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    primitives::IconName,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    App, ClickEvent, Context, Entity, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder,
};

use crate::app::sequence_window::SequenceWindow;

/// Manejador de clic que actúa sobre el editor.
pub fn on(
    this: &Entity<SequenceWindow>,
    f: impl Fn(&mut SequenceWindow, &mut Context<SequenceWindow>) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let this = this.clone();
    move |_, _, cx| {
        this.update(cx, |w, cx| {
            f(w, cx);
            cx.notify();
        })
    }
}

pub fn editor(w: &SequenceWindow, this: Entity<SequenceWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let root = div()
        .size_full()
        .flex()
        .flex_col()
        .bg(colors.bg)
        .text_color(colors.fg);
    let main = w.main.read(cx);
    let Ok(plant) = &main.plant else {
        return root.p_6().child("No hay proyecto abierto.");
    };
    let status = main.status.clone();
    let Some(seq) = w.current(plant) else {
        return root
            .child(top_bar(w, plant, None, status, &this, cx))
            .child(
                div()
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Heading::h3("El proyecto no tiene secuencias"))
                    .child(
                        Button::new("primera", "Crear una secuencia")
                            .variant(ButtonVariant::Primary)
                            .on_click(on(&this, |w, cx| {
                                let id = w.main.update(cx, |m, cx| {
                                    cx.notify();
                                    m.new_sequence()
                                });
                                w.show(Some(id));
                            })),
                    ),
            );
    };
    let locked = SequenceWindow::locked(plant, seq);
    root.child(top_bar(w, plant, Some(seq), status, &this, cx))
        .child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .child(palette(w, locked, &this, cx))
                .child(diagram::diagram(w, plant, seq, this.clone(), cx))
                .child(node::inspector(w, plant, seq, locked, &this, cx)),
        )
}

fn separator(cx: &App) -> impl IntoElement {
    div().w_px().h_5().mx_1().bg(cx.theme().colors.border)
}

fn top_bar(
    w: &SequenceWindow,
    plant: &Plant,
    seq: Option<&Sequence>,
    status: Option<String>,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let run = plant.run();
    let busy = run.is_some_and(|r| !r.status.is_over());
    let tabs = plant.project.sequences.iter().map(|s| {
        let id = s.id.clone();
        let running = run.is_some_and(|r| r.sequence_id == s.id && !r.status.is_over());
        let chosen = seq.is_some_and(|c| c.id == s.id);
        let b = Button::new(format!("pestana-{}", s.id), s.name.clone())
            .variant(if chosen {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            })
            .on_click(on(this, move |w, _| w.show(Some(id.clone()))));
        if running { b.icon(IconName::Lock) } else { b }
    });
    let seq_id = seq.map(|s| s.id.clone());
    let (dup, del) = (seq_id.clone(), seq_id.clone());
    let history = plant.history();
    let here = seq.and_then(|s| run.filter(|r| r.sequence_id == s.id));
    let state = here.map(|r| r.status);
    let line = match (seq, here) {
        (Some(s), Some(r)) => format!(
            "{} · paso {} de {} · {:.0} s",
            r.status.label(),
            (r.step + 1).min(s.steps.len()),
            s.steps.len(),
            r.step_elapsed_s
        ),
        _ => "Detenida".into(),
    };
    let start = seq_id.clone();
    let controls = div()
        .flex()
        .items_center()
        .gap_1()
        .child(
            IconButton::new("ejecutar", IconName::Play)
                .tooltip("Ejecutar")
                .disabled(busy || seq.is_none())
                .on_click(on(this, move |w, cx| {
                    if let Some(sequence_id) = start.clone() {
                        w.run(Command::StartSequence { sequence_id }, cx)
                    }
                })),
        )
        .child(match state {
            Some(RunStatus::Paused) => IconButton::new("pausar", IconName::Play)
                .tooltip("Reanudar")
                .on_click(on(this, |w, cx| w.run(Command::ResumeSequence, cx))),
            _ => IconButton::new("pausar", IconName::Pause)
                .tooltip("Pausar")
                .disabled(state != Some(RunStatus::Running))
                .on_click(on(this, |w, cx| w.run(Command::PauseSequence, cx))),
        })
        .child(
            Button::new(
                "continuar",
                if state == Some(RunStatus::WaitingAuthorization) {
                    "Autorizar"
                } else {
                    "Continuar"
                },
            )
            .variant(ButtonVariant::Ghost)
            .disabled(!matches!(
                state,
                Some(RunStatus::WaitingOperator | RunStatus::WaitingAuthorization)
            ))
            .on_click(on(this, |w, cx| w.run(Command::ContinueSequence, cx))),
        )
        .child(
            IconButton::new("abortar", IconName::CircleStop)
                .tooltip("Abortar")
                .disabled(!busy)
                .on_click(on(this, |w, cx| w.run(Command::AbortSequence, cx))),
        )
        .child(div().text_sm().text_color(colors.fg_muted).child(line));
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .px_2()
        .py_1()
        .border_b_1()
        .border_color(colors.border)
        .bg(colors.surface)
        .children(tabs)
        .child(
            IconButton::new("nueva", IconName::Plus)
                .tooltip("Nueva secuencia")
                .disabled(busy)
                .on_click(on(this, |w, cx| {
                    let id = w.main.update(cx, |m, cx| {
                        cx.notify();
                        m.new_sequence()
                    });
                    w.show(Some(id));
                })),
        )
        .child(
            IconButton::new("duplicar", IconName::Copy)
                .tooltip("Duplicar la secuencia")
                .disabled(busy || seq.is_none())
                .on_click(on(this, move |w, cx| {
                    let Some(id) = dup.clone() else { return };
                    let new = w.main.update(cx, |m, cx| {
                        cx.notify();
                        m.duplicate_sequence(&id)
                    });
                    w.show(new);
                })),
        )
        .child(
            IconButton::new("borrar", IconName::Trash2)
                .tooltip("Borrar la secuencia (se puede deshacer)")
                .disabled(busy || seq.is_none())
                .on_click(on(this, move |w, cx| {
                    let Some(id) = del.clone() else { return };
                    w.main.update(cx, |m, cx| {
                        m.remove_sequence(&id);
                        cx.notify();
                    });
                    w.show(None);
                })),
        )
        .when(seq.is_some(), |d| {
            d.child(div().w_48().child(w.name.clone()))
        })
        .child(separator(cx))
        .child(controls)
        .child(separator(cx))
        .child(
            IconButton::new("deshacer", IconName::Undo2)
                .tooltip("Deshacer (Ctrl+Z)")
                .disabled(!history.can_undo())
                .on_click(on(this, |w, cx| w.run(Command::Undo, cx))),
        )
        .child(
            IconButton::new("rehacer", IconName::Redo2)
                .tooltip("Rehacer (Ctrl+Y)")
                .disabled(!history.can_redo())
                .on_click(on(this, |w, cx| w.run(Command::Redo, cx))),
        )
        .child(div().flex_1())
        .children(status.map(|s| div().text_sm().text_color(colors.danger).child(s)))
}

fn palette(
    w: &SequenceWindow,
    locked: bool,
    this: &Entity<SequenceWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let add = |kind: StepKind, icon: IconName, tip: &'static str| {
        let _ = tip;
        Button::new(format!("agregar-{kind:?}"), kind.label())
            .icon(icon)
            .variant(ButtonVariant::Secondary)
            .disabled(locked)
            .on_click(on(this, move |w, cx| w.add_node(kind, cx)))
    };
    let map = w.show_map;
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w_40()
        .p_2()
        .gap_2()
        .border_r_1()
        .border_color(colors.border)
        .child(div().text_sm().font_weight(gpui::FontWeight::SEMIBOLD).child("Agregar nodo"))
        .child(add(StepKind::Action, IconName::Power, "Enciende o apaga equipos"))
        .child(add(StepKind::Wait, IconName::Hourglass, "Espera una condición o un tiempo"))
        .child(add(StepKind::Decision, IconName::GitBranch, "Pregunta y sale por Sí o por No"))
        .child(add(StepKind::Authorization, IconName::Lock, "Espera el visto bueno de un supervisor"))
        .child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child("Se agrega después del nodo elegido. Arrastra el punto verde (Sí) o el rojo (No) hasta otro nodo para conectarlos; suéltalo en Fin o en vacío para terminar ahí. Supr borra el nodo, Ctrl+Z deshace."),
        )
        .child(div().flex_1())
        .child(
            Button::new("ver-mapa", if map { "Ocultar minimapa" } else { "Mostrar minimapa" })
                .variant(ButtonVariant::Ghost)
                .on_click(on(this, |w, _| w.show_map = !w.show_map)),
        )
}
