//! Burbujas ISA-5.1 de los instrumentos montados en un equipo: las letras arriba y el número
//! abajo; la forma y la línea central dicen dónde se lee (círculo en campo o tablero, línea
//! doble en tablero auxiliar, discontinua detrás del tablero, cuadrado con círculo en DCS,
//! cuadrado con rombo en PLC, hexágono en computadora). Van a la derecha del equipo, unidas a él
//! por la línea de conexión al proceso, y son de tamaño fijo como la etiqueta. Las de un sensor
//! en tubería van sobre la tubería, en su posición. Clic: graficar; doble clic: su pestaña.

use brew_core::{BubbleLine, BubbleShape, Equipment, Ne107, Plant, PositionMm, Sensor};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, div,
    prelude::FluentBuilder, px,
};

use crate::app::PlantWindow;

/// Diámetro de la burbuja, separación y largo de la línea de conexión, en px.
const D: f32 = 40.0;
const GAP: f32 = 6.0;
const LEAD: f32 = 18.0;

/// «TT-101» → («TT», «101»).
fn split(tag: &str) -> (String, String) {
    let letters: String = tag.chars().take_while(char::is_ascii_alphabetic).collect();
    let number = tag[letters.len()..]
        .trim_start_matches(['-', ' '])
        .to_string();
    (letters, number)
}

fn bubble(plant: &Plant, s: &Sensor, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let (letters, number) = split(&s.tag);
    let status = plant.diagnosis(&s.id).status;
    // El color dice el diagnóstico NE 107, no decora: tinta normal si está OK.
    let ink = match status {
        Ne107::Ok => colors.fg,
        Ne107::Failure => colors.danger,
        _ => colors.warning,
    };
    let shape = s.location.shape();
    let round = matches!(shape, BubbleShape::Circle | BubbleShape::CircleInSquare);
    let circle = div()
        .relative()
        .size(px(D))
        .when(round, |d| {
            d.rounded_full()
                .border_1()
                .border_color(ink)
                .bg(colors.surface)
        })
        .when(!round, |d| d.child(outline(shape, ink, colors.surface)))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .text_size(px(10.0))
        .line_height(px(12.0))
        .text_color(ink)
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(letters))
        .child(middle(s.location.line(), ink))
        .child(div().child(number));
    let id = s.id.clone();
    let framed = if matches!(
        shape,
        BubbleShape::CircleInSquare | BubbleShape::DiamondInSquare
    ) {
        div().border_1().border_color(ink).child(circle)
    } else {
        div().child(circle)
    };
    framed
        .id(format!("burbuja-{}", s.id))
        .cursor_pointer()
        .on_mouse_up(MouseButton::Left, {
            let (up, id) = (this.clone(), id.clone());
            move |_, _, cx| {
                up.update(cx, |w, cx| {
                    if w.signal_release(id.clone()) {
                        cx.notify();
                    }
                })
            }
        })
        .on_mouse_down(MouseButton::Left, move |ev, _, cx| {
            cx.stop_propagation();
            let double = ev.click_count >= 2;
            this.update(cx, |w, cx| {
                if w.pid.locked(crate::views::layer_kinds::L_INSTRUMENTS) {
                    return;
                }
                if w.tool == crate::app::Tool::Signal {
                    w.signal_pick(id.clone());
                } else if double {
                    w.open_sensor(id.clone(), cx);
                } else {
                    w.show_trend(id.clone());
                }
                cx.notify();
            })
        })
}

/// La línea central según dónde se lee (ISA-5.1): ninguna, continua, doble o discontinua.
fn middle(line: BubbleLine, ink: gpui::Hsla) -> gpui::AnyElement {
    let bar = || div().w(px(D)).h(px(1.0)).bg(ink);
    match line {
        BubbleLine::None => div().into_any_element(),
        BubbleLine::Solid => bar().into_any_element(),
        BubbleLine::Double => div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(bar())
            .child(bar())
            .into_any_element(),
        BubbleLine::Dashed => div()
            .flex()
            .gap(px(3.0))
            .children((0..5).map(|_| div().w(px(5.0)).h(px(1.0)).bg(ink)))
            .into_any_element(),
    }
}

/// Rombo (PLC) o hexágono (función de computadora), pintados en el cuadro de la burbuja.
fn outline(shape: BubbleShape, ink: gpui::Hsla, fill: gpui::Hsla) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (x, y) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
            let r = D / 2.0 - 1.0;
            let (cx_, cy_) = (x + D / 2.0, y + D / 2.0);
            let pts: Vec<(f32, f32)> = match shape {
                BubbleShape::Hexagon => (0..6)
                    .map(|k| {
                        let a = std::f32::consts::PI / 3.0 * k as f32;
                        (cx_ + r * a.cos(), cy_ + r * a.sin())
                    })
                    .collect(),
                _ => vec![
                    (cx_, cy_ - r),
                    (cx_ + r, cy_),
                    (cx_, cy_ + r),
                    (cx_ - r, cy_),
                ],
            };
            let at = |(a, b): (f32, f32)| gpui::point(px(a), px(b));
            let mut f = gpui::PathBuilder::fill();
            let mut st = gpui::PathBuilder::stroke(px(1.0));
            f.move_to(at(pts[0]));
            st.move_to(at(pts[0]));
            for q in &pts[1..] {
                f.line_to(at(*q));
                st.line_to(at(*q));
            }
            f.close();
            st.line_to(at(pts[0]));
            if let Ok(p) = f.build() {
                window.paint_path(p, fill);
            }
            if let Ok(p) = st.build() {
                window.paint_path(p, ink);
            }
        },
    )
    .absolute()
    .inset_0()
}

/// Centro de la burbuja de un sensor en px de la vista, para unirle líneas de señal; sin la
/// capa de instrumentos, el centro de su equipo.
pub fn center(w: &PlantWindow, plant: &Plant, s: &Sensor) -> Option<(f32, f32)> {
    let view = w.viewport;
    if let Some(m) = s.pipe.as_ref().filter(|_| w.show_instruments) {
        let c = plant
            .project
            .connections
            .iter()
            .find(|c| c.id == m.connection_id)?;
        let (x, y) = super::pipes::along(&super::pipes::route(w, plant, c)?, m.at_pct);
        return Some((x, y - LEAD - D / 2.0));
    }
    let e = plant
        .project
        .equipment(&s.equipment_id)
        .filter(|e| w.shows(plant, e))?;
    let (dx, dy) = w.drag_offset_mm(&e.id);
    let (x, y) = view.to_view(crate::scale::to_canvas(PositionMm {
        x: e.position.x + dx,
        y: e.position.y + dy,
    }));
    let (bw, bh) = (
        crate::scale::len(e.size.width) * view.zoom,
        crate::scale::len(e.size.height) * view.zoom,
    );
    if !w.show_instruments {
        return Some((x + bw / 2.0, y + bh / 2.0));
    }
    let own: Vec<&Sensor> = plant
        .project
        .sensors
        .iter()
        .filter(|o| o.equipment_id == e.id && o.pipe.is_none())
        .collect();
    let k = own.iter().position(|o| o.id == s.id)? as f32;
    let top = (bh - own.len() as f32 * (D + GAP)).max(0.0) / 2.0;
    Some((x + bw + LEAD + D / 2.0, y + top + k * (D + GAP) + D / 2.0))
}

/// Las burbujas de los sensores de `e`, para un cuerpo de `bw` × `bh` px.
pub fn bubbles(
    plant: &Plant,
    e: &Equipment,
    (bw, bh): (f32, f32),
    this: Entity<PlantWindow>,
    cx: &App,
) -> Vec<gpui::AnyElement> {
    let ink = cx.theme().colors.fg_muted;
    let own: Vec<&Sensor> = plant
        .project
        .sensors
        .iter()
        .filter(|s| s.equipment_id == e.id && s.pipe.is_none())
        .collect();
    let top = (bh - own.len() as f32 * (D + GAP)).max(0.0) / 2.0;
    own.into_iter()
        .enumerate()
        .flat_map(|(k, s)| {
            let y = top + k as f32 * (D + GAP);
            [
                div()
                    .absolute()
                    .left(px(bw))
                    .top(px(y + D / 2.0))
                    .w(px(LEAD))
                    .h(px(1.0))
                    .bg(ink)
                    .into_any_element(),
                div()
                    .absolute()
                    .left(px(bw + LEAD))
                    .top(px(y))
                    .child(bubble(plant, s, this.clone(), cx))
                    .into_any_element(),
            ]
        })
        .collect()
}

/// Las burbujas de los sensores en tuberías, sobre su punto de la tubería con su línea.
pub fn on_pipes(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> Vec<gpui::AnyElement> {
    let ink = cx.theme().colors.fg_muted;
    plant
        .project
        .sensors
        .iter()
        .filter_map(|s| {
            let m = s.pipe.as_ref()?;
            let c = plant
                .project
                .connections
                .iter()
                .find(|c| c.id == m.connection_id)?;
            let (x, y) = super::pipes::along(&super::pipes::route(w, plant, c)?, m.at_pct);
            Some([
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y - LEAD))
                    .w(px(1.0))
                    .h(px(LEAD))
                    .bg(ink)
                    .into_any_element(),
                div()
                    .absolute()
                    .left(px(x - D / 2.0))
                    .top(px(y - LEAD - D))
                    .child(bubble(plant, s, this.clone(), cx))
                    .into_any_element(),
            ])
        })
        .flatten()
        .collect()
}

/// Un punto para elegir cada tubería, en su mitad; la elegida se resalta.
pub fn pipe_handles(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> Vec<gpui::AnyElement> {
    let colors = &cx.theme().colors;
    plant
        .project
        .connections
        .iter()
        .filter(|c| !c.style.hidden)
        .filter_map(|c| {
            let (x, y) = super::pipes::along(&super::pipes::route(w, plant, c)?, 50.0);
            let on = w.selected_pipe.as_ref() == Some(&c.id);
            let (id, this) = (c.id.clone(), this.clone());
            let size = if on { 12.0 } else { 8.0 };
            Some(
                div()
                    .id(format!("tuberia-{}", c.id))
                    .absolute()
                    .left(px(x - size / 2.0))
                    .top(px(y - size / 2.0))
                    .size(px(size))
                    .rounded_full()
                    .border_1()
                    .border_color(if on { colors.accent } else { colors.fg_muted })
                    .bg(colors.surface)
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                        cx.stop_propagation();
                        this.update(cx, |w, cx| {
                            w.select_pipe(id.clone());
                            w.show_inspector = true;
                            cx.notify();
                        })
                    })
                    .into_any_element(),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn tag_splits_into_letters_and_number() {
        assert_eq!(super::split("TT-101"), ("TT".into(), "101".into()));
        assert_eq!(super::split("AT201"), ("AT".into(), "201".into()));
    }
}
