//! Panel de capas: el `LayerPanel` de Ely con todos los equipos (del frente al fondo) y las
//! tuberías. Clic selecciona (Mayús o Ctrl suma), la casilla muestra u oculta, F2 renombra y
//! arrastrar cambia el orden de dibujo. Los sensores se ven en el inspector de su equipo.

use brew_core::{EditCommand, ElementId, Plant};
use ely_gpui_component::{
    canvas::{Corner, Frame, LayerPanel, Shape, ShapeKind},
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, SharedString, Styled, div};

use crate::app::PlantWindow;
use crate::scale;

/// Las tuberías llevan este prefijo en la lista para no confundirse con un equipo.
const PIPE: &str = "tuberia:";

fn pipe_key(id: &ElementId) -> String {
    format!("{PIPE}{}", id.0)
}

pub fn layers(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let p = &plant.project;
    let frame = |pos: brew_core::PositionMm, size: brew_core::SizeMm| {
        let (x, y) = scale::to_canvas(pos);
        Frame::new(x, y, scale::len(size.width), scale::len(size.height))
    };
    // Primero las tuberías: quedan al fondo de la lista, que se lee del frente al fondo.
    let pipes = p.connections.iter().map(|c| {
        let name = format!(
            "Tubería {} → {}",
            tag(plant, &c.from.element_id),
            tag(plant, &c.to.element_id)
        );
        Shape::new(
            pipe_key(&c.id),
            name,
            ShapeKind::Line(Corner::BottomRight),
            Frame::new(0.0, 0.0, 1.0, 1.0),
        )
        .hidden(c.style.hidden)
    });
    let equipment = p.equipment.iter().map(|e| {
        let kind = match e.style.shape {
            brew_core::Shape::Ellipse => ShapeKind::Ellipse,
            _ => ShapeKind::Rect,
        };
        Shape::new(
            e.id.0.clone(),
            format!("{} · {}", e.tag, e.kind.label()),
            kind,
            frame(e.position, e.size),
        )
        .hidden(e.style.hidden)
        .locked(e.style.locked)
    });
    let (select, show, rename, restack) = (this.clone(), this.clone(), this.clone(), this);
    let panel = LayerPanel::new("capas", pipes.chain(equipment).collect::<Vec<_>>())
        .selected(w.selection().into_iter().map(|id| id.0))
        .on_select(move |keys, _, cx| {
            let ids = equipment_ids(keys);
            select.update(cx, |w, cx| {
                w.select_all_of(ids);
                cx.notify();
            })
        })
        .on_show(move |keys, _, cx| {
            let shown: Vec<SharedString> = keys.to_vec();
            show.update(cx, |w, cx| {
                w.show_only(&shown);
                cx.notify();
            })
        })
        .on_rename(move |key, name, _, cx| {
            let (id, tag) = (ElementId::new(key.to_string()), name.to_string());
            rename.update(cx, |w, cx| {
                // El nombre de la lista lleva « · tipo»: se renombra con lo de antes.
                let tag = tag.split(" · ").next().unwrap_or_default().to_string();
                w.edit(EditCommand::Rename {
                    equipment_id: id,
                    tag,
                });
                cx.notify();
            })
        })
        .on_restack(move |keys, _, cx| {
            let order = equipment_ids(keys);
            restack.update(cx, |w, cx| {
                w.edit(EditCommand::Restack { order });
                cx.notify();
            })
        });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().colors.fg_muted)
                .child("Clic elige (Mayús suma) · casilla oculta · F2 renombra · arrastra para ordenar"),
        )
        .child(div().flex().flex_col().flex_1().min_h_0().child(panel))
}

fn tag(plant: &Plant, id: &ElementId) -> String {
    plant
        .project
        .equipment(id)
        .map_or_else(|| id.0.clone(), |e| e.tag.clone())
}

fn equipment_ids(keys: &[SharedString]) -> Vec<ElementId> {
    keys.iter()
        .filter(|k| !k.starts_with(PIPE))
        .map(|k| ElementId::new(k.to_string()))
        .collect()
}

impl PlantWindow {
    /// Deja visibles solo `shown` (equipos y tuberías), en un solo cambio.
    pub fn show_only(&mut self, shown: &[SharedString]) {
        let Ok(plant) = &self.plant else { return };
        let visible = |key: String| shown.iter().any(|s| s.as_ref() == key);
        let mut commands = Vec::new();
        for e in &plant.project.equipment {
            let hidden = !visible(e.id.0.clone());
            if hidden != e.style.hidden {
                let style = brew_core::Style {
                    hidden,
                    ..e.style.clone()
                };
                commands.push(EditCommand::SetStyle {
                    equipment_id: e.id.clone(),
                    style,
                });
            }
        }
        for c in &plant.project.connections {
            let hidden = !visible(pipe_key(&c.id));
            if hidden != c.style.hidden {
                let style = brew_core::PipeStyle {
                    hidden,
                    ..c.style.clone()
                };
                commands.push(EditCommand::SetPipeStyle {
                    connection_id: c.id.clone(),
                    style,
                });
            }
        }
        if !commands.is_empty() {
            self.edit(EditCommand::Batch {
                label: "Mostrar u ocultar".into(),
                commands,
            });
        }
    }
}
