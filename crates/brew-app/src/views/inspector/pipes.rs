//! Pestaña «Conexiones»: DN de cada boquilla y tuberías que entran o salen del equipo, con su
//! aspecto y su botón para quitarlas.

use brew_core::{EditCommand, Equipment, Plant, PortKind};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::{act, pipe_style};

/// DN que se ofrecen para una boquilla (ISO 6708).
const DNS: [u16; 9] = [10, 15, 20, 25, 32, 40, 50, 65, 80];

/// DN de cada boquilla de fluido: vacío toma el de la línea; si difieren, «Problemas de diseño»
/// pide una reducción.
pub fn port_dns(e: &Equipment, this: &Entity<PlantWindow>) -> Vec<gpui::AnyElement> {
    e.ports
        .iter()
        .filter(|p| p.kind == PortKind::Fluid)
        .map(|p| {
            let label = p.dn.map_or("DN de la línea".into(), |d| format!("DN{d}"));
            let options = std::iter::once((None, "DN de la línea".to_string()))
                .chain(DNS.iter().map(|d| (Some(*d), format!("DN{d}"))));
            let (equipment_id, port_id) = (e.id.clone(), p.id.clone());
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .text_sm()
                .child(format!("Boquilla {}", p.id))
                .child(crate::views::rules::menu(
                    format!("dn-{}-{}", e.id, p.id),
                    label,
                    options,
                    !e.style.locked,
                    this,
                    move |w, dn, _| {
                        w.edit(EditCommand::SetPortDn {
                            equipment_id: equipment_id.clone(),
                            port_id: port_id.clone(),
                            dn,
                        })
                    },
                ))
                .into_any_element()
        })
        .collect()
}

/// Tuberías que entran o salen del equipo, cada una con su botón para quitarla.
pub fn connections(
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Vec<gpui::AnyElement> {
    plant
        .project
        .connections
        .iter()
        .filter(|c| c.from.element_id == e.id || c.to.element_id == e.id)
        .map(|c| {
            let id = c.id.clone();
            div()
                .flex()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_x_2()
                .text_sm()
                .child(format!(
                    "{}.{} → {}.{}",
                    c.from.element_id, c.from.port_id, c.to.element_id, c.to.port_id
                ))
                .child(
                    Button::new(format!("desconectar-{}", c.id), "Quitar")
                        .variant(ButtonVariant::Ghost)
                        .on_click(act(this, move |w| {
                            w.edit(EditCommand::Disconnect {
                                connection_id: id.clone(),
                            })
                        })),
                )
                .child(pipe_style(c, this, cx))
                .into_any_element()
        })
        .collect()
}
