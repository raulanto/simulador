//! Árbol «Qué va dónde» de la pestaña Capas: cada equipo con lo anclado a él (⚓) y sus
//! instrumentos, y cada tubería con sus instrumentos en línea. Clic elige; arrastrar una
//! resistencia, extractor o difusor dentro de un recipiente lo ancla, y sacarlo al primer nivel
//! lo suelta (con deshacer).

use brew_core::{EditCommand, ElementId, Plant};
use ely_gpui_component::{
    lists::{DropAt, Tree, TreeNode},
    primitives::IconName,
};
use gpui::{App, Entity, IntoElement, SharedString, Styled, px};

use crate::app::PlantWindow;

const SENSOR: &str = "sensor:";
const PIPE: &str = "linea:";

/// El árbol de la planta, para ver y probar sin ventana.
pub fn nodes(plant: &Plant) -> Vec<TreeNode> {
    let p = &plant.project;
    let sensors = |owner: &ElementId| {
        p.sensors
            .iter()
            .filter(|s| &s.equipment_id == owner && s.pipe.is_none())
            .map(|s| {
                TreeNode::new(format!("{SENSOR}{}", s.id), s.tag.clone())
                    .icon(IconName::Gauge)
                    .note(s.kind.label())
            })
            .collect::<Vec<_>>()
    };
    let equipment = p
        .equipment
        .iter()
        .filter(|e| e.mounted_on.is_none())
        .map(|e| {
            let hosted = p
                .equipment
                .iter()
                .filter(|m| m.mounted_on.as_ref() == Some(&e.id))
                .map(|m| {
                    TreeNode::new(m.id.0.clone(), format!("⚓ {}", m.tag))
                        .icon(IconName::Link)
                        .note(m.kind.label())
                        .children(sensors(&m.id))
                });
            let loose = e.kind.mountable().then_some("sin anclar");
            TreeNode::new(e.id.0.clone(), e.tag.clone())
                .icon(IconName::Box)
                .note(loose.unwrap_or(e.kind.label()))
                .children(hosted)
                .children(sensors(&e.id))
        });
    let pipes = p.connections.iter().map(|c| {
        let name = p
            .designation(c)
            .unwrap_or_else(|| format!("{} → {}", c.from.element_id, c.to.element_id));
        TreeNode::new(format!("{PIPE}{}", c.id), name)
            .icon(IconName::Spline)
            .children(
                p.sensors
                    .iter()
                    .filter(|s| s.pipe.as_ref().is_some_and(|m| m.connection_id == c.id))
                    .map(|s| {
                        TreeNode::new(format!("{SENSOR}{}", s.id), s.tag.clone())
                            .icon(IconName::Gauge)
                            .note("en línea")
                    }),
            )
    });
    equipment.chain(pipes).collect()
}

pub fn mount_tree(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    _cx: &App,
) -> impl IntoElement {
    let (pick, drop) = (this.clone(), this.clone());
    let roots: Vec<SharedString> = plant
        .project
        .equipment
        .iter()
        .filter(|e| e.mounted_on.is_none())
        .map(|e| e.id.0.clone().into())
        .collect();
    Tree::new("arbol-planta", nodes(plant))
        .open(roots)
        .selected(w.selection().into_iter().map(|id| id.0))
        .on_select(move |keys, _, cx| {
            let Some(key) = keys.last() else { return };
            let key = key.to_string();
            pick.update(cx, |w, cx| {
                if let Some(c) = key.strip_prefix(PIPE) {
                    w.select_pipe(ElementId::new(c));
                } else if let Some(s) = key.strip_prefix(SENSOR) {
                    let owner = w
                        .plant
                        .as_ref()
                        .ok()
                        .and_then(|p| p.project.sensor(&ElementId::new(s)))
                        .map(|s| s.equipment_id.clone());
                    if let Some(owner) = owner {
                        w.select(owner, false);
                    }
                } else {
                    w.select(ElementId::new(key), false);
                }
                cx.notify();
            })
        })
        .on_move(move |dragged, target, at, _, cx| {
            let (dragged, target) = (dragged.to_string(), target.to_string());
            if dragged.contains(':') || target.contains(':') {
                return;
            }
            drop.update(cx, |w, cx| {
                let host = match at {
                    DropAt::Inside => Some(ElementId::new(target)),
                    DropAt::Before | DropAt::After => None,
                };
                w.edit(EditCommand::Anchor {
                    equipment_id: ElementId::new(dragged),
                    host,
                });
                cx.notify();
            })
        })
        .h(px(220.0))
}
