//! Panel del elemento seleccionado: parámetros, estado, conexiones, sensores y su bitácora.

use brew_core::{Command, EditCommand, Equipment, EquipmentState, Plant, Sensor};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::Badge,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::trend::trend;
use super::{act, event_log, readout};
use crate::app::PlantWindow;
use crate::scale::format_length;
use crate::theme::state_tone;

fn row(label: &'static str, value: String, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .justify_between()
        .gap_2()
        .text_sm()
        .child(div().text_color(cx.theme().colors.fg_muted).child(label))
        .child(value)
}

fn sensor_line(s: &Sensor) -> String {
    let unit = s.unit.symbol();
    format!(
        "{} · {} a {} {unit} · res. {}",
        s.tag, s.range.min, s.range.max, s.resolution,
    )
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
        return panel.child(Heading::h4("Elemento")).child(
            div()
                .text_sm()
                .text_color(cx.theme().colors.fg_muted)
                .child("Selecciona un equipo en el plano para ver sus parámetros y su bitácora."),
        );
    };
    panel
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(Heading::h4(e.tag.clone()))
                .child(Badge::new(e.state.label()).tone(state_tone(e.state)).dot()),
        )
        .child(row("Tipo", e.kind.label().into(), cx))
        .child(row(
            "Posición",
            format!("{:.0}, {:.0} mm", e.position.x, e.position.y),
            cx,
        ))
        .child(row(
            "Tamaño",
            format!(
                "{} × {}",
                format_length(e.size.width),
                format_length(e.size.height)
            ),
            cx,
        ))
        .child(row(
            "Potencia",
            e.power_w.map_or("—".into(), |p| format!("{p:.0} W")),
            cx,
        ))
        .child(resize_buttons(e, plant.grid.step_mm, &this))
        .children(connections(e, plant, &this))
        .children(sensors(w, e, plant, &this, cx))
        .child(fault_button(e, &this))
        .child({
            let id = e.id.clone();
            Button::new("quitar", "Quitar del plano")
                .variant(ButtonVariant::Ghost)
                .on_click(act(&this, move |w| {
                    w.edit(EditCommand::RemoveEquipment {
                        equipment_id: id.clone(),
                    })
                }))
        })
        .child(Heading::h4("Bitácora del elemento"))
        .child(event_log(
            "bitacora-elemento",
            plant.log().for_source(&e.id),
        ))
}

fn resize_buttons(e: &Equipment, step: f64, this: &Entity<PlantWindow>) -> impl IntoElement {
    let button = |key: &'static str, label: &'static str, dw: f64, dh: f64| {
        let (id, size) = (e.id.clone(), e.size);
        Button::new(key, label)
            .variant(ButtonVariant::Secondary)
            .on_click(act(this, move |w| w.resize_by(id.clone(), size, dw, dh)))
    };
    div()
        .flex()
        .flex_wrap()
        .gap_1()
        .child(button("ancho-menos", "Ancho −", -step, 0.0))
        .child(button("ancho-mas", "Ancho +", step, 0.0))
        .child(button("alto-menos", "Alto −", 0.0, -step))
        .child(button("alto-mas", "Alto +", 0.0, step))
}

/// Tuberías que entran o salen del equipo, cada una con su botón para quitarla.
fn connections(e: &Equipment, plant: &Plant, this: &Entity<PlantWindow>) -> Vec<gpui::AnyElement> {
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
                .into_any_element()
        })
        .collect()
}

/// Cada sensor con su lectura en vivo y su botón para graficarlo; debajo, la tendencia.
fn sensors(
    w: &PlantWindow,
    e: &Equipment,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Vec<gpui::AnyElement> {
    let own: Vec<&Sensor> = plant
        .project
        .sensors
        .iter()
        .filter(|s| s.equipment_id == e.id)
        .collect();
    let charted = own
        .iter()
        .find(|s| w.chart.as_ref() == Some(&s.id))
        .or(own.first())
        .copied();
    let mut rows: Vec<gpui::AnyElement> = own
        .iter()
        .map(|s| {
            let id = s.id.clone();
            let on = charted.is_some_and(|c| c.id == s.id);
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .text_sm()
                .child(div().min_w_0().child(sensor_line(s)))
                .child(
                    div()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(readout::reading(plant, s)),
                )
                .child(
                    Button::new(format!("graficar-{}", s.id), "Graficar")
                        .variant(if on {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .on_click(act(this, move |w| w.show_trend(id.clone()))),
                )
                .into_any_element()
        })
        .collect();
    rows.extend(charted.map(|s| trend(w, plant, s, cx).into_any_element()));
    rows
}

/// Solo en modo prueba: provoca o restablece una falla del equipo.
fn fault_button(e: &Equipment, this: &Entity<PlantWindow>) -> impl IntoElement {
    let id = e.id.clone();
    let faulted = e.state == EquipmentState::Fault;
    Button::new(
        "falla",
        if faulted {
            "Restablecer falla"
        } else {
            "Simular falla"
        },
    )
    .variant(ButtonVariant::Ghost)
    .on_click(act(this, move |w| {
        let equipment_id = id.clone();
        w.run(if faulted {
            Command::ResetFault { equipment_id }
        } else {
            Command::InjectFault { equipment_id }
        })
    }))
}
