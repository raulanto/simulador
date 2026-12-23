//! Inspector del elemento: cabecera fija con etiqueta, estado y acciones rápidas, y debajo una
//! sección a la vez (General, Diseño, Restricciones, Conexiones, Sensores, Bitácora), cada una
//! con su propio desplazamiento. La sección elegida se conserva al cambiar de elemento.

mod general;
mod pipe;
mod pipe_faults;
mod pipe_join;
mod pipe_live;
mod pipes;
pub(crate) mod sensor_detail;
mod sensors;

pub(crate) use sensors::normalized;

use brew_core::{Command, EditCommand, Equipment, EquipmentState, Plant};
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton, ToggleGroup, ToggleItem},
    data_display::Badge,
    primitives::IconName,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use super::console::{Which, console};
use super::{act, constraints, design};
use crate::app::{InspectorTab, PlantWindow};
use crate::theme::state_tone;

const TABS: [(InspectorTab, &str, IconName, &str); 6] = [
    (InspectorTab::General, "general", IconName::Info, "General"),
    (InspectorTab::Design, "diseno", IconName::Palette, "Diseño"),
    (
        InspectorTab::Constraints,
        "restricciones",
        IconName::Pin,
        "Restricciones",
    ),
    (
        InspectorTab::Connections,
        "conexiones",
        IconName::Spline,
        "Conexiones",
    ),
    (
        InspectorTab::Sensors,
        "sensores",
        IconName::Gauge,
        "Sensores",
    ),
    (
        InspectorTab::Log,
        "bitacora",
        IconName::FileText,
        "Bitácora",
    ),
];

fn muted(text: impl Into<gpui::SharedString>, cx: &App) -> gpui::Div {
    div()
        .text_sm()
        .text_color(cx.theme().colors.fg_muted)
        .child(text.into())
}

pub fn inspector(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let panel = div().flex().flex_col().gap_2().min_h_0().flex_1();
    let Some(e) = w
        .selected
        .as_ref()
        .and_then(|id| plant.project.equipment(id))
    else {
        if let Some(c) = w
            .selected_pipe
            .as_ref()
            .and_then(|id| plant.project.connections.iter().find(|c| &c.id == id))
        {
            return panel.child(pipe::pipe_inspector(w, plant, c, this, cx));
        }
        return panel
            .child(header(Heading::h4("Elemento"), vec![], &this))
            .child(muted(
                "Selecciona un equipo en el plano, o el punto de una tubería, para ver sus parámetros y su bitácora.",
                cx,
            ));
    };
    // Las secciones propias de una tubería no existen en un equipo.
    let tab = if TABS.iter().any(|t| t.0 == w.inspector_tab) {
        w.inspector_tab
    } else {
        InspectorTab::General
    };
    let title = TABS.iter().find(|t| t.0 == tab).map_or("", |t| t.3);
    let body: AnyElement = match tab {
        InspectorTab::Log => div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(console(
                Which::Element,
                "Bitácora del elemento",
                w.element_log,
                plant,
                w.older_log()
                    .iter()
                    .filter(|x| x.source_id == e.id)
                    .chain(plant.log().for_source(&e.id)),
                this.clone(),
                cx,
            ))
            .into_any_element(),
        _ => {
            let content: AnyElement = match tab {
                InspectorTab::General => general::general(e, plant, &this, cx).into_any_element(),
                InspectorTab::Design => design(e, &this, cx).into_any_element(),
                InspectorTab::Constraints => constraints(e, plant, &this, cx)
                    .map(IntoElement::into_any_element)
                    .unwrap_or_else(|| {
                        muted(
                            "Este equipo no va montado en un recipiente: no tiene restricciones.",
                            cx,
                        )
                        .into_any_element()
                    }),
                InspectorTab::Connections => {
                    let rows = pipes::connections(e, plant, &this, cx);
                    let empty = rows.is_empty().then(|| muted("Sin tuberías.", cx));
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(pipes::port_dns(e, &this))
                        .children(rows)
                        .children(empty)
                        .into_any_element()
                }
                _ => {
                    let rows = sensors::sensors(w, e, plant, &this, cx);
                    let empty = rows.is_empty().then(|| muted("Sin sensores.", cx));
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(rows)
                        .children(empty)
                        .into_any_element()
                }
            };
            // El contenido conserva su alto natural y la sección se desplaza.
            div()
                .id("inspector-cuerpo")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(div().pb_2().child(content))
                .into_any_element()
        }
    };
    let more = w.selection().len().saturating_sub(1);
    let mut marks = vec![
        Badge::new(e.state.label())
            .tone(state_tone(e.state))
            .dot()
            .into_any_element(),
    ];
    if more > 0 {
        marks.push(Badge::new(format!("+{more} elegidos")).into_any_element());
    }
    marks.extend(actions(e, &this));
    panel
        .child(header(Heading::h4(e.tag.clone()), marks, &this))
        .child(sections(tab, this.clone()))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(body)
}

/// Encender o apagar, simular o restablecer una falla y quitar del plano.
fn actions(e: &Equipment, this: &Entity<PlantWindow>) -> Vec<AnyElement> {
    let (id, state) = (e.id.clone(), e.state);
    let power = IconButton::new("encender", IconName::Power)
        .variant(if state == EquipmentState::On {
            ButtonVariant::Subtle
        } else {
            ButtonVariant::Ghost
        })
        .tooltip(match state {
            EquipmentState::On => "Apagar",
            EquipmentState::Fault => "Restablecer la falla",
            _ => "Encender",
        })
        .on_click(act(this, move |w| w.toggle_equipment(id.clone(), state)));
    let id = e.id.clone();
    let faulted = state == EquipmentState::Fault;
    let fault = IconButton::new("falla", IconName::TriangleAlert)
        .variant(ButtonVariant::Ghost)
        .tooltip(if faulted {
            "Restablecer falla"
        } else {
            "Simular falla (modo prueba)"
        })
        .on_click(act(this, move |w| {
            let equipment_id = id.clone();
            w.run(if faulted {
                Command::ResetFault { equipment_id }
            } else {
                Command::InjectFault { equipment_id }
            })
        }));
    let id = e.id.clone();
    let remove = IconButton::new("quitar", IconName::Trash2)
        .variant(ButtonVariant::Ghost)
        .tooltip("Quitar del plano")
        .on_click(act(this, move |w| {
            w.edit(EditCommand::RemoveEquipment {
                equipment_id: id.clone(),
            })
        }));
    vec![
        power.into_any_element(),
        fault.into_any_element(),
        remove.into_any_element(),
    ]
}

/// Selector de sección con iconos y su nombre en el tooltip.
fn sections(tab: InspectorTab, this: Entity<PlantWindow>) -> impl IntoElement {
    let picked = TABS.iter().find(|t| t.0 == tab).map_or("general", |t| t.1);
    TABS.iter()
        .fold(
            ToggleGroup::new("secciones-inspector"),
            |g, (_, value, icon, tip)| g.item(ToggleItem::new(*value).icon(*icon).tooltip(*tip)),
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

/// Título del inspector, sus marcas y acciones, y el botón para cerrarlo.
fn header(title: Heading, marks: Vec<AnyElement>, this: &Entity<PlantWindow>) -> impl IntoElement {
    // Las marcas pasan a otra línea si no caben; cerrar queda siempre arriba a la derecha.
    div()
        .flex()
        .items_start()
        .gap_2()
        .child(
            div()
                .flex()
                .flex_wrap()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_2()
                .child(title)
                .children(marks),
        )
        .child(
            IconButton::new("cerrar-inspector", IconName::X)
                .variant(ButtonVariant::Ghost)
                .tooltip("Ocultar el inspector")
                .on_click(act(this, |w| w.show_inspector = false)),
        )
}
