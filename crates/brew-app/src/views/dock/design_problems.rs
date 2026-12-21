//! Vista «Problemas de diseño»: los errores y avisos de diseño de todas las líneas (PN, material,
//! velocidad, pendiente, reducciones, tramos muertos, cruces, designaciones). Clic en una fila:
//! elige la tubería en el plano; doble clic: abre su pestaña de línea.

use brew_core::Plant;
use brew_core::piping::check::{self, Level};
use ely_gpui_component::{
    data_display::{Badge, Tone},
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use crate::app::PlantWindow;

pub fn design_problems(
    plant: &Plant,
    id: u32,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let mut problems = check::problems(p);
    problems.sort_by_key(|x| x.level);
    let rows = problems.into_iter().enumerate().map(|(i, x)| {
        let name = p
            .connections
            .iter()
            .find(|c| c.id == x.connection_id)
            .and_then(|c| p.designation(c))
            .unwrap_or_else(|| x.connection_id.0.clone());
        let (label, tone) = match x.level {
            Level::Error => ("Error", Tone::Danger),
            Level::Warning => ("Aviso", Tone::Warning),
        };
        let (line, this) = (x.connection_id.clone(), this.clone());
        div()
            .id(("problema-diseno", id as usize * 4096 + i))
            .flex()
            .items_center()
            .gap_2()
            .py_1()
            .text_sm()
            .border_b_1()
            .border_color(colors.border)
            .hover(|s| s.bg(colors.surface))
            .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                let (line, double) = (line.clone(), e.click_count == 2);
                this.update(cx, |w, cx| {
                    w.select_pipe(line.clone());
                    w.show_inspector = true;
                    if double {
                        w.open_line(line, cx);
                    }
                    cx.notify();
                })
            })
            .child(Badge::new(label).tone(tone))
            .child(div().w_48().flex_none().truncate().child(name))
            .child(div().flex_1().min_w_0().child(x.text))
    });
    let rows: Vec<_> = rows.collect();
    let empty = rows.is_empty().then(|| {
        div()
            .text_sm()
            .text_color(colors.fg_muted)
            .child("Sin problemas de diseño.")
    });
    div()
        .id(("problemas-diseno", id as usize))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .children(rows)
        .children(empty)
}
