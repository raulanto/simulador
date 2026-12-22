//! Una fila de circuito de la lista de cargas: protección, maniobra, cable y cargas en menús,
//! la carga calculada y disparar o rearmar (modo prueba).

use brew_core::electrical::{
    Circuit, ElectricalCommand, ProtectionKind, RATINGS_A, SECTIONS_MM2, Switching, load,
};
use brew_core::{Command, EditCommand, ElementId, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::views::{act, rules::menu};

/// Cambia un circuito y lo guarda (con deshacer).
fn change(w: &mut PlantWindow, id: &ElementId, f: impl FnOnce(&mut Circuit)) {
    let Ok(plant) = &w.plant else { return };
    let Some(mut c) = plant.project.electrical.circuit(id).cloned() else {
        return;
    };
    f(&mut c);
    w.edit(EditCommand::SetCircuit {
        circuit: Box::new(c),
    });
}

fn tags(plant: &Plant, ids: &[ElementId]) -> String {
    let t: Vec<_> = ids
        .iter()
        .map(|id| {
            plant
                .project
                .equipment(id)
                .map_or(id.0.clone(), |e| e.tag.clone())
        })
        .collect();
    if t.is_empty() {
        "sin cargas".into()
    } else {
        t.join(", ")
    }
}

pub(super) fn circuit_row(
    plant: &Plant,
    c: &Circuit,
    can: bool,
    test: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let l = load(&plant.project, c, false);
    let id = c.id.clone();
    let powered: Vec<(ElementId, String)> = plant
        .project
        .equipment
        .iter()
        .filter(|e| e.power_w.is_some_and(|p| p > 0.0))
        .map(|e| {
            let on = if c.loads.contains(&e.id) { "✓ " } else { "" };
            (
                e.id.clone(),
                format!("{on}{} · {:.0} W", e.tag, e.power_w.unwrap_or(0.0)),
            )
        })
        .collect();
    let board = plant
        .project
        .electrical
        .board(&c.board_id)
        .map_or("?", |b| b.tag.as_str());
    let state = if c.tripped {
        Badge::new("Disparado").tone(Tone::Danger)
    } else {
        Badge::new("Con tensión").tone(Tone::Success)
    };
    let use_tone = if l.use_pct > 100.0 {
        Tone::Danger
    } else if l.use_pct > 80.0 {
        Tone::Warning
    } else {
        Tone::Neutral
    };
    let (i1, i2, i3, i4, i5, i6) = (
        id.clone(),
        id.clone(),
        id.clone(),
        id.clone(),
        id.clone(),
        id,
    );
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .py_1()
        .border_b_1()
        .border_color(colors.border)
        .text_sm()
        .child(div().w(px(70.0)).child(format!("{board}{}", c.tag)))
        .child(
            div()
                .w(px(110.0))
                .child(format!("{:.0} V · {}F", c.voltage_v, c.phases)),
        )
        .child(menu(
            gpui::SharedString::from(format!("cto-prot-{}", c.id)),
            format!(
                "{} {:.0} A{}",
                c.protection.kind.label(),
                c.protection.rating_a,
                if c.protection.rcd { " + RCD" } else { "" }
            ),
            ProtectionKind::ALL
                .iter()
                .map(|k| (Some(*k), format!("Tipo: {}", k.label())))
                .chain(
                    RATINGS_A
                        .iter()
                        .map(|r| (None::<ProtectionKind>, format!("{r:.0} A"))),
                )
                .chain([(None, "Diferencial 30 mA sí / no".to_string())])
                .enumerate()
                .map(|(n, (k, t))| ((n, k), t)),
            can,
            this,
            move |w, (n, k), _| {
                change(w, &i1, |c| match k {
                    Some(k) => c.protection.kind = k,
                    None if n >= ProtectionKind::ALL.len() + RATINGS_A.len() => {
                        c.protection.rcd = !c.protection.rcd
                    }
                    None => c.protection.rating_a = RATINGS_A[n - ProtectionKind::ALL.len()],
                })
            },
        ))
        .child(menu(
            gpui::SharedString::from(format!("cto-maniobra-{}", c.id)),
            format!(
                "{}{}",
                c.switching.label(),
                if c.switching.letter().is_empty() {
                    String::new()
                } else {
                    format!(" -{}", c.switching.letter())
                }
            ),
            Switching::ALL.iter().map(|s| (*s, s.label().to_string())),
            can,
            this,
            move |w, s, _| change(w, &i2, |c| c.switching = s),
        ))
        .child(menu(
            gpui::SharedString::from(format!("cto-cable-{}", c.id)),
            format!(
                "{} mm² · {:.0} m (aguanta {:.0} A)",
                c.cable.section_mm2, c.cable.length_m, l.ampacity_a
            ),
            SECTIONS_MM2
                .iter()
                .map(|s| (Some(*s), format!("{s} mm²")))
                .chain(
                    [5.0, 10.0, 20.0, 30.0, 50.0]
                        .iter()
                        .map(|m| (None, format!("Largo {m} m"))),
                )
                .enumerate()
                .map(|(n, (s, t))| ((n, s), t)),
            can,
            this,
            move |w, (n, s), _| {
                change(w, &i3, |c| match s {
                    Some(s) => c.cable.section_mm2 = s,
                    None => {
                        c.cable.length_m = [5.0, 10.0, 20.0, 30.0, 50.0][n - SECTIONS_MM2.len()]
                    }
                })
            },
        ))
        .child(menu(
            gpui::SharedString::from(format!("cto-cargas-{}", c.id)),
            format!("Cargas: {}", tags(plant, &c.loads)),
            powered,
            can,
            this,
            move |w, e, _| {
                change(w, &i4, |c| {
                    if let Some(i) = c.loads.iter().position(|x| x == &e) {
                        c.loads.remove(i);
                    } else {
                        c.loads.push(e);
                    }
                })
            },
        ))
        .child(
            div()
                .w(px(150.0))
                .child(format!("{:.0} W · {:.1} A", l.power_w, l.current_a)),
        )
        .child(Badge::new(format!("uso {:.0} %", l.use_pct)).tone(use_tone))
        .child(
            Badge::new(format!("caída {:.1} %", l.drop_pct)).tone(if l.drop_pct > 5.0 {
                Tone::Warning
            } else {
                Tone::Neutral
            }),
        )
        .child(state)
        .child(
            Button::new(
                format!("cto-disparar-{}", c.id),
                if c.tripped { "Rearmar" } else { "Disparar" },
            )
            .variant(ButtonVariant::Outline)
            .disabled(!test)
            .on_click(act(this, move |w| {
                let tripped = w
                    .plant
                    .as_ref()
                    .ok()
                    .and_then(|p| p.project.electrical.circuit(&i5))
                    .is_some_and(|c| c.tripped);
                w.run(Command::Electrical(if tripped {
                    ElectricalCommand::Reset {
                        circuit_id: i5.clone(),
                    }
                } else {
                    ElectricalCommand::Trip {
                        circuit_id: i5.clone(),
                    }
                }));
            })),
        )
        .child(
            Button::new(format!("cto-quitar-{}", c.id), "Quitar")
                .variant(ButtonVariant::Ghost)
                .disabled(!can)
                .on_click(act(this, move |w| {
                    w.edit(EditCommand::RemoveElectrical { id: i6.clone() })
                })),
        )
        .into_any_element()
}
