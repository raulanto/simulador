//! Vista «Estado de instrumentos»: tabla de todos los sensores con tag, lectura, unidad,
//! estado NE 107, la alarma activa más alta, calidad de la lectura y última calibración. Se
//! filtra por texto (tag, equipo o tubería) y se ordena con un clic en la columna. Doble clic
//! en una fila: la pestaña del sensor.

use brew_core::{Plant, Sensor, Severity};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    data_display::{Badge, Tone},
    forms::Input,
    primitives::{Icon, IconName},
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::app::PlantWindow;
use crate::app::dock::Tab;
use crate::theme::severity_tone;
use crate::views::readout;
use crate::views::rules::quality;

const COLUMNS: [(&str, f32); 7] = [
    ("Tag", 90.0),
    ("Lectura", 110.0),
    ("Unidad", 70.0),
    ("NE 107", 80.0),
    ("Alarma", 110.0),
    ("Calidad", 110.0),
    ("Calibración", 140.0),
];

struct Row<'a> {
    s: &'a Sensor,
    value: f64,
    alarm: Option<(Severity, String)>,
    reliable: bool,
    diagnosis: Severity,
}

fn row<'a>(plant: &Plant, s: &'a Sensor) -> Row<'a> {
    let alarm = plant
        .alerts()
        .open()
        .filter(|a| a.sensor_id == s.id && a.state.is_active())
        .max_by_key(|a| a.severity)
        .map(|a| (a.severity, a.source.code()));
    Row {
        s,
        value: plant.readings().get(&s.id).copied().unwrap_or(f64::NAN),
        alarm,
        reliable: quality(plant, s).0,
        diagnosis: plant.diagnosis(&s.id).status.severity(),
    }
}

fn compare(a: &Row, b: &Row, column: usize) -> std::cmp::Ordering {
    match column {
        1 => a.value.total_cmp(&b.value),
        2 => a.s.unit.symbol().cmp(b.s.unit.symbol()),
        3 => a.diagnosis.cmp(&b.diagnosis),
        4 => a
            .alarm
            .as_ref()
            .map(|x| x.0)
            .cmp(&b.alarm.as_ref().map(|x| x.0)),
        5 => a.reliable.cmp(&b.reliable),
        6 => {
            a.s.calibration
                .as_ref()
                .map(|c| c.at)
                .cmp(&b.s.calibration.as_ref().map(|c| c.at))
        }
        _ => a.s.tag.cmp(&b.s.tag),
    }
}

pub fn instruments(
    plant: &Plant,
    t: &Tab,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let id = t.id;
    let query = t
        .fields
        .as_ref()
        .map(|f| f.text.read(cx).text().to_lowercase())
        .unwrap_or_default();
    let p = &plant.project;
    let place = |s: &Sensor| {
        let e = p
            .equipment(&s.equipment_id)
            .map_or(String::new(), |e| e.tag.to_lowercase());
        let pipe = s
            .pipe
            .as_ref()
            .map_or(String::new(), |m| m.connection_id.0.to_lowercase());
        format!("{} {e} {pipe}", s.tag.to_lowercase())
    };
    let mut rows: Vec<Row> = p
        .sensors
        .iter()
        .filter(|s| query.is_empty() || place(s).contains(&query))
        .map(|s| row(plant, s))
        .collect();
    let (column, down) = t.sort.unwrap_or((0, false));
    rows.sort_by(|a, b| {
        let o = compare(a, b, column);
        if down { o.reverse() } else { o }
    });
    let head = COLUMNS.iter().enumerate().map(|(i, (name, width))| {
        let mark = match t.sort {
            Some((c, true)) if c == i => " ↓",
            Some((c, false)) if c == i => " ↑",
            _ => "",
        };
        let this = this.clone();
        div().w(px(*width)).child(
            Button::new(("orden", id as usize * 16 + i), format!("{name}{mark}"))
                .variant(ButtonVariant::Ghost)
                .on_click(move |_, _, cx| {
                    this.update(cx, |w, cx| {
                        if let Some(t) = w.dock.find(id) {
                            t.sort = Some(match t.sort {
                                Some((c, d)) if c == i => (i, !d),
                                _ => (i, false),
                            });
                        }
                        cx.notify();
                    })
                }),
        )
    });
    let lines = rows.iter().map(|r| {
        let s = r.s;
        let d = plant.diagnosis(&s.id);
        let cal = s.calibration.as_ref().map_or("—".to_string(), |c| {
            c.at.strftime("%Y-%m-%d %H:%M").to_string()
        });
        let alarm = match &r.alarm {
            Some((sev, code)) => Badge::new(code.clone()).tone(severity_tone(*sev)),
            None => Badge::new("Normal").tone(Tone::Neutral),
        };
        let (open, this) = (s.id.clone(), this.clone());
        let cell = |i: usize| div().w(px(COLUMNS[i].1)).min_w_0();
        div()
            .id(format!("instrumento-{id}-{}", s.id))
            .flex()
            .items_center()
            .text_sm()
            .py_1()
            .cursor_pointer()
            .border_b_1()
            .border_color(colors.border)
            .on_mouse_down(MouseButton::Left, move |ev, _, cx| {
                if ev.click_count >= 2 {
                    this.update(cx, |w, cx| {
                        w.open_sensor(open.clone(), cx);
                        cx.notify();
                    })
                }
            })
            .child(
                cell(0)
                    .px_2()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(s.tag.clone()),
            )
            .child(cell(1).px_2().child(readout::reading(plant, s)))
            .child(cell(2).px_2().child(plant.unit_of(s).symbol().to_string()))
            .child(
                cell(3)
                    .px_2()
                    .child(Badge::new(d.status.code()).tone(severity_tone(d.status.severity()))),
            )
            .child(cell(4).px_2().child(alarm))
            .child(
                cell(5).px_2().child(
                    Badge::new(if r.reliable {
                        "Confiable"
                    } else {
                        "No confiable"
                    })
                    .tone(if r.reliable {
                        Tone::Success
                    } else {
                        Tone::Danger
                    }),
                ),
            )
            .child(cell(6).px_2().text_color(colors.fg_muted).child(cal))
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_1()
        .children(t.fields.as_ref().map(|f| {
            Input::new(&f.text)
                .prefix(Icon::new(IconName::Search))
                .clearable()
        }))
        .child(div().flex().children(head))
        .child(
            div()
                .id(("instrumentos", id as usize))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .children(lines),
        )
        .child(div().text_xs().text_color(colors.fg_muted).child(format!(
            "{} de {} sensores · doble clic para abrir su pestaña",
            rows.len(),
            p.sensors.len()
        )))
}
