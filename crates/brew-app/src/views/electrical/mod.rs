//! Pestaña «Lista de cargas eléctricas»: acometida y tableros, cada circuito con su protección,
//! maniobra, cable y cargas (con potencia, corriente, uso de la protección y caída de tensión),
//! las cargas sin circuito con «Crear circuito», y los problemas de la capa (IEC 60364,
//! IEC 60617/81346). En modo prueba se puede disparar y rearmar cada protección.

use brew_core::electrical::{Board, Supply, load, problems, suggest};
use brew_core::{EditCommand, ElementId, Mode, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::{act, form};

mod row;
use row::circuit_row;

pub fn load_list(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let el = &p.electrical;
    let can = plant.can(&w.user, Permission::EditPlan);
    let test = plant.can(&w.user, Permission::OperateEquipment) && p.mode == Mode::Test;
    let mut body = Vec::new();
    // Acometida y tableros.
    let supply = form::section("Acometida y tableros", "IEC 81346: -XD acometida, -A tablero. La tensión del circuito debe ser la de la acometida (o la de fase en trifásica).", cx)
        .children(el.supplies.iter().map(|s| div().text_sm().child(format!("{} · {:.0} V · {} fase(s) · {:.0} Hz · {:.0} A máx.", s.tag, s.voltage_v, s.phases, s.frequency_hz, s.max_a))))
        .children(el.boards.iter().map(|b| div().text_sm().child(format!("{} · {} (de {})", b.tag, b.name, el.supply(&b.supply_id).map_or("?", |s| s.tag.as_str())))))
        .children(el.supplies.is_empty().then(|| {
            div().flex().flex_wrap().gap_2()
                .child(Button::new("electrico-crear-240", "Crear acometida 240 V monofásica y tablero").variant(ButtonVariant::Primary).disabled(!can)
                    .on_click(act(this, |w| create_supply(w, 240.0, 1))))
                .child(Button::new("electrico-crear-220-3f", "Crear acometida 220 V trifásica y tablero").variant(ButtonVariant::Outline).disabled(!can)
                    .on_click(act(this, |w| create_supply(w, 220.0, 3))))
        }));
    body.push(supply.into_any_element());
    // Circuitos.
    let total: f64 = el
        .circuits
        .iter()
        .map(|c| load(p, c, false).current_a)
        .sum();
    let circuits = form::section("Circuitos", "Protección, maniobra (SSR, contactor, variador), cable de cobre con PVC (IEC 60364-5-52, método C) y cargas. Una carga va en un solo circuito; si la protección dispara, sus cargas se apagan y no encienden hasta rearmarla.", cx)
        .children(el.circuits.iter().map(|c| circuit_row(plant, c, can, test, this, cx)))
        .child(div().text_sm().text_color(colors.fg_muted).child(format!(
            "{} circuitos · {:.1} A con todo encendido{}",
            el.circuits.len(),
            total,
            el.supplies.first().map_or(String::new(), |s| format!(" de {:.0} A de la acometida {}", s.max_a, s.tag))
        )));
    body.push(circuits.into_any_element());
    // Cargas sin circuito.
    let loose: Vec<_> = p
        .equipment
        .iter()
        .filter(|e| e.power_w.is_some_and(|w| w > 0.0) && el.circuit_of(&e.id).is_none())
        .collect();
    if !loose.is_empty() {
        let section = form::section("Cargas sin circuito", "«Crear circuito» propone protección de 1,25 veces la corriente, el cable que la protección cuida y la maniobra según la carga.", cx)
            .children(loose.into_iter().map(|e| {
                let id = e.id.clone();
                div().flex().items_center().gap_2().text_sm()
                    .child(div().flex_1().child(format!("{} · {} · {:.0} W", e.tag, e.kind.label(), e.power_w.unwrap_or(0.0))))
                    .child(Button::new(format!("cto-crear-{}", e.id), "Crear circuito").variant(ButtonVariant::Outline).disabled(!can || el.boards.is_empty())
                        .on_click(act(this, move |w| {
                            let Ok(plant) = &w.plant else { return };
                            match suggest(&plant.project, &id) {
                                Some(c) => w.edit(EditCommand::SetCircuit { circuit: Box::new(c) }),
                                None => w.status = Some("Primero crea la acometida y el tablero".into()),
                            }
                        })))
            }));
        body.push(section.into_any_element());
    }
    let found = problems(p);
    let section = form::section("Problemas", "Carga sin circuito, tensión incompatible, protección insuficiente, cable sin proteger y caída de tensión alta.", cx)
        .children(found.iter().map(|(_, tag, m)| div().flex().gap_2().text_sm().child(Badge::new(tag.clone()).tone(Tone::Warning)).child(m.clone())))
        .children(found.is_empty().then(|| div().text_sm().text_color(colors.fg_muted).child(if el.is_empty() { "Sin capa eléctrica: crea la acometida para revisar." } else { "Sin problemas." })))
        .children(w.status.clone().map(|s| div().text_sm().child(s)));
    body.push(section.into_any_element());
    form::page(
        "pagina-cargas",
        "Lista de cargas eléctricas".into(),
        "Acometida, tableros y circuitos con su carga, protección y cable.",
        vec![],
        body,
        cx,
    )
}

/// Acometida y tablero nuevos (un lote, con deshacer).
fn create_supply(w: &mut PlantWindow, voltage_v: f64, phases: u8) {
    let Ok(plant) = &w.plant else { return };
    let el = &plant.project.electrical;
    let supply = Supply {
        id: ElementId::new(format!("red-{}", el.supplies.len() + 1)),
        tag: el.next_tag("-XD"),
        voltage_v,
        phases,
        frequency_hz: 60.0,
        max_a: 63.0,
    };
    let board = Board {
        id: ElementId::new(format!("tablero-{}", el.boards.len() + 1)),
        tag: el.next_tag("-A"),
        name: "Tablero general".into(),
        supply_id: supply.id.clone(),
    };
    w.edit(EditCommand::SetSupply { supply });
    w.edit(EditCommand::SetBoard { board });
}
