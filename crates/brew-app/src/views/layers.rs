//! Panel de capas: el `LayerPanel` de Ely con todos los equipos (del frente al fondo) y las
//! tuberías. Clic selecciona (Mayús o Ctrl suma), la casilla muestra u oculta, F2 renombra y
//! arrastrar cambia el orden de dibujo. Los sensores se ven en el inspector de su equipo y en el
//! árbol «Qué va dónde» (`mount_tree`), que muestra lo anclado a cada recipiente. Arriba, el
//! árbol de áreas del P&ID con ocultar, aislar, bloquear, encuadrar y editar.

use brew_core::{EditCommand, ElementId, Plant};
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    canvas::{Corner, Frame, LayerPanel, Shape, ShapeKind},
    primitives::IconName,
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
    let areas_this = this.clone();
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
        .child(crate::views::layer_kinds::layer_kinds(w, &areas_this, cx))
        .child(areas(w, plant, &areas_this, cx))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().colors.fg_muted)
                .child("Qué va dónde · arrastra una resistencia dentro de su recipiente para anclarla"),
        )
        .child(super::mount_tree::mount_tree(w, plant, &areas_this, cx))
        .child(div().flex().flex_col().flex_1().min_h_0().child(panel))
}

/// Lo que hace un botón del árbol de áreas.
type AreaAction = dyn Fn(&mut PlantWindow, &mut gpui::Context<PlantWindow>);

/// Árbol de áreas (ISA-88) con ocultar, aislar, bloquear y encuadrar.
fn areas(w: &PlantWindow, plant: &Plant, this: &Entity<PlantWindow>, cx: &App) -> gpui::AnyElement {
    let d = &plant.project.drawing;
    if d.areas.is_empty() {
        return div().into_any_element();
    }
    let colors = &cx.theme().colors;
    let button = |id: String, icon: IconName, tip: &str, on: bool, f: Box<AreaAction>| {
        let this = this.clone();
        IconButton::new(id, icon)
            .tooltip(tip.to_string())
            .variant(if on {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            })
            .on_click(move |_, _, cx| {
                this.update(cx, |w, cx| {
                    f(w, cx);
                    cx.notify();
                })
            })
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .pb_2()
        .border_b_1()
        .border_color(colors.border)
        .child(div().text_xs().text_color(colors.fg_muted).child("Áreas"))
        .children(
            crate::views::pid::area_tree(plant)
                .into_iter()
                .filter_map(|(level, id)| {
                    let a = d.area(&id)?;
                    let isolated = w.pid.isolate.as_ref() == Some(&id);
                    let (i1, i2, i3, i4, i5) =
                        (id.clone(), id.clone(), id.clone(), id.clone(), id.clone());
                    Some(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .pl(gpui::px(level as f32 * 14.0))
                            .text_sm()
                            .child(div().flex_1().min_w_0().truncate().child(a.title()))
                            .child(button(
                                format!("area-ver-{id}"),
                                if a.hidden {
                                    IconName::EyeOff
                                } else {
                                    IconName::Eye
                                },
                                "Ocultar o mostrar el área y sus equipos",
                                a.hidden,
                                Box::new(move |w, _| w.change_area(&i1, |a| a.hidden = !a.hidden)),
                            ))
                            .child(button(
                                format!("area-aislar-{id}"),
                                IconName::Crosshair,
                                "Aislar: ver solo esta área",
                                isolated,
                                Box::new(move |w, _| {
                                    w.pid.isolate = if w.pid.isolate.as_ref() == Some(&i2) {
                                        None
                                    } else {
                                        Some(i2.clone())
                                    }
                                }),
                            ))
                            .child(button(
                                format!("area-bloquear-{id}"),
                                IconName::Lock,
                                "Bloquear: sus equipos no se mueven",
                                a.locked,
                                Box::new(move |w, _| w.change_area(&i3, |a| a.locked = !a.locked)),
                            ))
                            .child(button(
                                format!("area-encuadrar-{id}"),
                                IconName::Maximize2,
                                "Encuadrar el área en el plano",
                                false,
                                Box::new(move |w, _| w.zoom_to_area(&i4)),
                            ))
                            .child(button(
                                format!("area-editar-{id}"),
                                IconName::Pencil,
                                "Abrir en la pestaña Áreas",
                                false,
                                Box::new(move |w, cx| {
                                    w.pick_area(Some(i5.clone()), cx);
                                    w.open_drawing_panel();
                                }),
                            )),
                    )
                }),
        )
        .into_any_element()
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
