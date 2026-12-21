//! Inspector de una tubería: General (de dónde a dónde, quitarla), Estilo (color, grosor,
//! punteado), Instrumentos (sensores montados en ella con su lectura, y montar uno nuevo a una
//! posición) y Bitácora. Usa la sección elegida del inspector: Diseño es Estilo y Sensores es
//! Instrumentos.

use brew_core::{Connection, EditCommand, ElementId, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton, ToggleGroup, ToggleItem},
    forms::{Choice, Input, Select},
    primitives::IconName,
    typography::Heading,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use super::{header, muted};
use crate::app::rules_form::PIPE_AT;
use crate::app::{InspectorTab, PlantWindow};
use crate::views::console::{Which, console};
use crate::views::{act, act_cx, pipe_style, readout};

const TABS: [(InspectorTab, &str, IconName, &str); 4] = [
    (InspectorTab::General, "general", IconName::Info, "General"),
    (InspectorTab::Design, "diseno", IconName::Palette, "Estilo"),
    (
        InspectorTab::Sensors,
        "sensores",
        IconName::Gauge,
        "Instrumentos",
    ),
    (
        InspectorTab::Log,
        "bitacora",
        IconName::FileText,
        "Bitácora",
    ),
];

fn tab_of(t: InspectorTab) -> InspectorTab {
    if TABS.iter().any(|x| x.0 == t) {
        t
    } else {
        InspectorTab::General
    }
}

fn sections(tab: InspectorTab, this: Entity<PlantWindow>) -> impl IntoElement {
    let picked = TABS.iter().find(|t| t.0 == tab).map_or("general", |t| t.1);
    TABS.iter()
        .fold(
            ToggleGroup::new("secciones-tuberia"),
            |g, (_, v, icon, tip)| g.item(ToggleItem::new(*v).icon(*icon).tooltip(*tip)),
        )
        .selected([picked])
        .on_change(move |values, _, cx| {
            let Some(t) = values
                .first()
                .and_then(|v| TABS.iter().find(|t| t.1 == v.as_ref()))
            else {
                return;
            };
            let tab = t.0;
            this.update(cx, |w, cx| {
                w.inspector_tab = tab;
                cx.notify();
            })
        })
}

fn general(c: &Connection, plant: &Plant, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let tag = |id: &ElementId| {
        plant
            .project
            .equipment(id)
            .map_or(id.0.clone(), |e| e.tag.clone())
    };
    let id = c.id.clone();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .text_sm()
        .child(format!("De {}.{}", tag(&c.from.element_id), c.from.port_id))
        .child(format!("A {}.{}", tag(&c.to.element_id), c.to.port_id))
        .child(muted(
            "Quitarla se rechaza si tiene sensores que usa un interbloqueo o una secuencia.",
            cx,
        ))
        .child(
            div().child(
                Button::new(format!("desconectar-tub-{}", c.id), "Quitar la tubería")
                    .variant(ButtonVariant::Outline)
                    .on_click(act(this, move |w| {
                        w.edit(EditCommand::Disconnect {
                            connection_id: id.clone(),
                        })
                    })),
            ),
        )
        .into_any_element()
}

fn instruments(
    w: &PlantWindow,
    c: &Connection,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let can = plant.can(&w.user, Permission::EditPlan);
    let rows: Vec<AnyElement> = plant
        .project
        .sensors
        .iter()
        .filter(|s| s.pipe.as_ref().is_some_and(|m| m.connection_id == c.id))
        .map(|s| {
            let (view, gone) = (s.id.clone(), s.id.clone());
            let at = s.pipe.as_ref().map_or(0.0, |m| m.at_pct);
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_sm()
                .child(
                    div()
                        .flex_1()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(s.tag.clone()),
                )
                .child(format!("al {at:.0} %"))
                .child(readout::reading(plant, s))
                .child(
                    IconButton::new(format!("ver-tub-{}", s.id), IconName::Eye)
                        .tooltip(format!("Ver el estado de {}", s.tag))
                        .variant(ButtonVariant::Ghost)
                        .on_click(act_cx(this, move |w, cx| w.open_sensor(view.clone(), cx))),
                )
                .child(
                    IconButton::new(format!("quitar-tub-{}", s.id), IconName::Trash2)
                        .tooltip(format!("Quitar {}; no se puede si algo lo usa", s.tag))
                        .variant(ButtonVariant::Ghost)
                        .disabled(!can)
                        .on_click(act(this, move |w| w.unmount_sensor(gone.clone()))),
                )
                .into_any_element()
        })
        .collect();
    let empty = rows
        .is_empty()
        .then(|| muted("Sin instrumentos en esta tubería.", cx));
    let choices: Vec<Choice> = plant
        .project
        .instruments
        .iter()
        .map(|t| Choice::new(t.id.0.clone(), format!("{} · {}", t.letters(), t.name)))
        .collect();
    let pick = {
        let this = this.clone();
        let mut s = Select::new(format!("montar-tub-{}", c.id), choices)
            .placeholder("Instrumento del catálogo")
            .on_change(move |v, _, cx| {
                let id = ElementId::new(v.to_string());
                this.update(cx, |w, cx| {
                    w.form.rules.pipe_mount = Some(id);
                    cx.notify();
                })
            });
        if let Some(m) = &w.form.rules.pipe_mount {
            s = s.selected(m.0.clone());
        }
        s
    };
    let on = c.id.clone();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .children(rows)
        .children(empty)
        .child(muted(
            "El tag sale del equipo aguas arriba; para otro número de lazo, renómbralo en su pestaña.",
            cx,
        ))
        .child(
            div()
                .flex()
                .gap_1()
                .items_center()
                .child(div().flex_1().child(pick))
                .child(
                    div()
                        .w_24()
                        .children(w.form.field(PIPE_AT).map(|f| Input::new(f).suffix("%"))),
                )
                .child(
                    IconButton::new(format!("montar-tub-boton-{}", c.id), IconName::Plus)
                        .tooltip("Montar el instrumento en la tubería, a la posición escrita (50 % si vacía)")
                        .variant(ButtonVariant::Outline)
                        .disabled(!can || w.form.rules.pipe_mount.is_none())
                        .on_click(act_cx(this, move |w, cx| w.mount_on_pipe(on.clone(), cx))),
                ),
        )
        .into_any_element()
}

pub fn pipe_inspector(
    w: &PlantWindow,
    plant: &Plant,
    c: &Connection,
    this: Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let tab = tab_of(w.inspector_tab);
    let title = TABS.iter().find(|t| t.0 == tab).map_or("", |t| t.3);
    let body: AnyElement = match tab {
        InspectorTab::Log => div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(console(
                Which::Element,
                "Bitácora de la tubería",
                w.element_log,
                plant,
                plant.log().for_source(&c.id),
                this.clone(),
                cx,
            ))
            .into_any_element(),
        _ => {
            let content = match tab {
                InspectorTab::Design => pipe_style(c, &this, cx).into_any_element(),
                InspectorTab::Sensors => instruments(w, c, plant, &this, cx),
                _ => general(c, plant, &this, cx),
            };
            div()
                .id("inspector-tuberia")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(div().pb_2().child(content))
                .into_any_element()
        }
    };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .min_h_0()
        .flex_1()
        .child(header(
            Heading::h4(format!("Tubería {}", c.id)),
            vec![],
            &this,
        ))
        .child(sections(tab, this.clone()))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(body)
        .into_any_element()
}
