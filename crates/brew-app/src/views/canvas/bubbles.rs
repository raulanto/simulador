//! Burbujas ISA-5.1 de los instrumentos montados en un equipo: círculo con las letras arriba y
//! el número abajo; sin línea si se lee en campo, con línea si en el tablero principal y además
//! dentro de un cuadrado si en el sistema de control. Van a la derecha del equipo, unidas a él
//! por la línea de conexión al proceso, y son de tamaño fijo como la etiqueta. Clic: graficar.

use brew_core::{Equipment, Location, Ne107, Plant, Sensor};
use ely_gpui_component::theme::ActiveTheme;
use gpui::{
    App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, div, px,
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
    let circle = div()
        .size(px(D))
        .rounded_full()
        .border_1()
        .border_color(ink)
        .bg(colors.surface)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .text_size(px(10.0))
        .line_height(px(12.0))
        .text_color(ink)
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(letters))
        .children((s.location != Location::Field).then(|| div().w(px(D)).h(px(1.0)).bg(ink)))
        .child(div().child(number));
    let id = s.id.clone();
    let framed = if s.location == Location::Dcs {
        div().border_1().border_color(ink).child(circle)
    } else {
        div().child(circle)
    };
    framed
        .id(format!("burbuja-{}", s.id))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |_, _, cx| {
            cx.stop_propagation();
            this.update(cx, |w, cx| {
                w.show_trend(id.clone());
                cx.notify();
            })
        })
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
        .filter(|s| s.equipment_id == e.id)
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

#[cfg(test)]
mod tests {
    #[test]
    fn tag_splits_into_letters_and_number() {
        assert_eq!(super::split("TT-101"), ("TT".into(), "101".into()));
        assert_eq!(super::split("AT201"), ("AT".into(), "201".into()));
    }
}
