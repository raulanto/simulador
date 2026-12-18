//! Restricciones de lo montado (`ConstraintsEditor` de Ely) y aspecto de las tuberías.

use brew_core::{Connection, Constraints, EditCommand, Equipment, Line, Pin, PipeStyle, Plant};
use ely_gpui_component::{
    canvas::{self, ConstraintsEditor, color_well},
    forms::{NumberInput, Switch},
    theme::ActiveTheme,
};
use gpui::{App, Entity, Hsla, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::theme::{from_hsla, user_color};

fn to_ely(p: Pin) -> canvas::Pin {
    match p {
        Pin::Start => canvas::Pin::Start,
        Pin::End => canvas::Pin::End,
        Pin::Both => canvas::Pin::Both,
        Pin::Center => canvas::Pin::Center,
        Pin::Scale => canvas::Pin::Scale,
    }
}

fn from_ely(p: canvas::Pin) -> Pin {
    match p {
        canvas::Pin::Start => Pin::Start,
        canvas::Pin::End => Pin::End,
        canvas::Pin::Both => Pin::Both,
        canvas::Pin::Center => Pin::Center,
        canvas::Pin::Scale => Pin::Scale,
    }
}

/// Solo para lo montado en un recipiente: cómo lo sigue al moverlo o cambiarle el tamaño.
pub fn constraints(
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Option<impl IntoElement> {
    let parent = plant.project.equipment(e.mounted_on.as_ref()?)?;
    let on = e.constraints.is_some();
    let toggle = {
        let (id, this) = (e.id.clone(), this.clone());
        Switch::new(format!("seguir-{}", e.id), on)
            .label("Seguir al recipiente")
            .on_change(move |v, _, cx| {
                let c = v.then(Constraints::default);
                this.update(cx, |w, cx| {
                    w.edit(EditCommand::SetConstraints {
                        equipment_id: id.clone(),
                        constraints: c,
                    });
                    cx.notify();
                })
            })
    };
    let editor = e.constraints.map(|c| {
        let (id, this) = (e.id.clone(), this.clone());
        let now = canvas::Constraints {
            across: to_ely(c.across),
            down: to_ely(c.down),
        };
        ConstraintsEditor::new(format!("pines-{}", e.id), now, move |c, _, cx| {
            let c = Constraints {
                across: from_ely(c.across),
                down: from_ely(c.down),
            };
            this.update(cx, |w, cx| {
                w.edit(EditCommand::SetConstraints {
                    equipment_id: id.clone(),
                    constraints: Some(c),
                });
                cx.notify();
            })
        })
    });
    Some(
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_sm().text_color(cx.theme().colors.fg_muted).child(format!(
                "Montado en {}: con restricciones lo acompaña al moverlo o cambiarle el tamaño.",
                parent.tag
            )))
            .child(toggle)
            .children(editor),
    )
}

/// Color y grosor de una tubería.
pub fn pipe_style(c: &Connection, this: &Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let pick = {
        let (id, this, now) = (c.id.clone(), this.clone(), c.style.clone());
        move |h: Hsla, _: &mut gpui::Window, cx: &mut App| {
            let style = PipeStyle {
                color: Some(from_hsla(h)),
                ..now.clone()
            };
            this.update(cx, |w, cx| {
                w.edit(EditCommand::SetPipeStyle {
                    connection_id: id.clone(),
                    style,
                });
                cx.notify();
            })
        }
    };
    let width = {
        let (id, this, now) = (c.id.clone(), this.clone(), c.style.clone());
        NumberInput::new(format!("grosor-{}", c.id), c.style.width_mm)
            .range(0.0, 500.0)
            .precision(0)
            .suffix("mm")
            .on_commit(move |v, _, cx| {
                let style = PipeStyle {
                    width_mm: v,
                    ..now.clone()
                };
                this.update(cx, |w, cx| {
                    w.edit(EditCommand::SetPipeStyle {
                        connection_id: id.clone(),
                        style,
                    });
                    cx.notify();
                })
            })
    };
    let dashed = {
        let (id, this, now) = (c.id.clone(), this.clone(), c.style.clone());
        Switch::new(format!("punteada-{}", c.id), now.line == Line::Dashed)
            .label("Punteada")
            .on_change(move |v, _, cx| {
                let line = if v { Line::Dashed } else { Line::Solid };
                let style = PipeStyle {
                    line,
                    ..now.clone()
                };
                this.update(cx, |w, cx| {
                    w.edit(EditCommand::SetPipeStyle {
                        connection_id: id.clone(),
                        style,
                    });
                    cx.notify();
                })
            })
    };
    let color = c.style.color.map_or(colors.fg_muted, user_color);
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(color_well(
            cx,
            format!("color-{}", c.id).into(),
            color,
            pick,
        ))
        .child(div().w_32().child(width))
        .child(dashed)
}
