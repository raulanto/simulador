//! Pestaña «Señales y anotaciones»: líneas de señal ISA-5.1 entre instrumentos y equipos (alta
//! y baja) y anotaciones del plano (texto, llamada, cota, nube de revisión), con las
//! herramientas para dibujar una nueva.

use brew_core::drawing::{AnnotationKind, SignalKind};
use brew_core::{EditCommand, ElementId, Permission, Plant};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::pick;
use crate::app::pid_form::MARK_TEXT;
use crate::app::{PlantWindow, Tool};
use crate::views::form::{self, Field, field};
use crate::views::rules::menu;
use crate::views::{act, act_cx};

fn name(plant: &Plant, id: &ElementId) -> String {
    let p = &plant.project;
    p.sensor(id)
        .map(|s| s.tag.clone())
        .or_else(|| p.equipment(id).map(|e| e.tag.clone()))
        .unwrap_or_else(|| format!("{id} (no existe)"))
}

pub fn marks_page(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    form::page(
        "pagina-senales",
        "Señales y anotaciones".into(),
        "Lo que se dibuja sobre el proceso: señales de instrumentos y notas.",
        vec![],
        mark_sections(w, plant, this, true, cx),
        cx,
    )
}

/// Señales y anotaciones, en la pestaña o en el panel lateral. `editor`: con el texto de la
/// anotación elegida (el panel lo pone arriba, aparte).
pub(crate) fn mark_sections(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    editor: bool,
    cx: &App,
) -> Vec<AnyElement> {
    let p = &plant.project;
    let d = &p.drawing;
    let can = plant.can(&w.user, Permission::EditPlan);
    let s = &w.form.pid;
    let ends: Vec<(Option<ElementId>, String)> = p
        .sensors
        .iter()
        .map(|x| (Some(x.id.clone()), format!("{} (instrumento)", x.tag)))
        .chain(p.equipment.iter().map(|e| {
            (
                Some(e.id.clone()),
                format!("{} · {}", e.tag, e.kind.label()),
            )
        }))
        .collect();
    let label =
        |id: &Option<ElementId>| id.as_ref().map_or("elegir".to_string(), |i| name(plant, i));
    let signals = form::section(
        "Líneas de señal",
        "ISA-5.1: de un instrumento al equipo que manda o a otro instrumento. El trazo dice el tipo.",
        cx,
    )
    .children(d.signals.iter().map(|l| {
        let id = l.id.clone();
        div()
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .child(div().flex_1().child(format!("{} → {} · {} ({})", name(plant, &l.from), name(plant, &l.to), l.kind.label(), l.kind.stroke())))
            .child(
                Button::new(format!("senal-quitar-{}", l.id), "Quitar")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act(this, move |w| w.edit(EditCommand::RemoveSignal { signal_id: id.clone() }))),
            )
    }))
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(menu("senal-desde", format!("Desde: {}", label(&s.signal_from)), ends.clone(), can, this, |w, v, _| w.form.pid.signal_from = v))
            .child(menu("senal-hasta", format!("Hasta: {}", label(&s.signal_to)), ends, can, this, |w, v, _| w.form.pid.signal_to = v))
            .child(menu(
                "senal-tipo",
                format!("Tipo: {}", s.signal_kind.label()),
                SignalKind::ALL.iter().map(|k| (*k, format!("{} · {}", k.label(), k.stroke()))),
                can,
                this,
                |w, k, _| w.form.pid.signal_kind = k,
            ))
            .child(
                Button::new("senal-agregar", "Agregar línea de señal")
                    .variant(ButtonVariant::Primary)
                    .disabled(!can)
                    .on_click(act(this, |w| w.add_signal())),
            ),
    );
    let tools = AnnotationKind::ALL.iter().map(|k| {
        let k = *k;
        Button::new(
            format!("anotar-{}", k.label()),
            format!("Dibujar: {}", k.label()),
        )
        .variant(ButtonVariant::Ghost)
        .disabled(!can)
        .on_click(act(this, move |w| {
            w.set_tool(Tool::Annotate(k));
            w.form.sheet = None;
        }))
    });
    let notes = form::section(
        "Anotaciones",
        "Texto (un clic), llamada, cota y nube de revisión (dos clics). Clic en una anotación del plano la abre aquí.",
        cx,
    )
    .child(div().flex().flex_wrap().gap_2().children(tools))
    .child(div().flex().flex_wrap().gap_2().children(d.annotations.iter().map(|a| {
        let id = a.id.clone();
        let text = if a.kind == AnnotationKind::Dimension {
            crate::scale::format_length(a.length_mm())
        } else {
            a.text.clone()
        };
        pick(format!("nota-{}", a.id), format!("{} · {text}", a.kind.label()), s.note.as_ref() == Some(&a.id))
            .on_click(act_cx(this, move |w, cx| w.pick_note(Some(id.clone()), cx)))
    })))
    .children(editor.then(|| note_editor(w, plant, this, cx)).flatten());
    vec![
        signals.into_any_element(),
        notes.into_any_element(),
        div()
            .text_sm()
            .child(w.status.clone().unwrap_or_default())
            .into_any_element(),
    ]
}

/// El texto y quitar de la anotación elegida, en la pestaña o arriba del panel lateral.
pub(crate) fn note_editor(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Option<AnyElement> {
    let can = plant.can(&w.user, Permission::EditPlan);
    let a = w.form.pid.note.as_ref().and_then(|id| {
        plant
            .project
            .drawing
            .annotations
            .iter()
            .find(|a| &a.id == id)
    })?;
    let id = a.id.clone();
    Some(
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(field(
                w,
                &Field::new(MARK_TEXT, "", "Texto")
                    .help("En una cota se agrega a la medida; en una nube es la revisión"),
                None,
                &[],
                cx,
            ))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("nota-guardar", "Guardar texto")
                            .variant(ButtonVariant::Primary)
                            .disabled(!can)
                            .on_click(act_cx(this, |w, cx| w.save_note(cx))),
                    )
                    .child(
                        Button::new("nota-quitar", "Quitar anotación")
                            .variant(ButtonVariant::Ghost)
                            .disabled(!can)
                            .on_click(act(this, move |w| {
                                w.edit(EditCommand::RemoveAnnotation {
                                    annotation_id: id.clone(),
                                });
                                w.form.pid.note = None;
                            })),
                    ),
            )
            .into_any_element(),
    )
}
