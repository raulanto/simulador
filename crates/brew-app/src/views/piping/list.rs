//! Pestaña «Lista de líneas»: todas las tuberías de fluido en una tabla con su designación,
//! extremos, servicio, clase, DN, diámetro interior, largo, codos, ΣK, volumen, condiciones de
//! diseño, aislamiento y problemas de diseño. Se filtra por texto, se ordena con un clic en la
//! columna, cada fila abre su línea y el pie exporta a CSV.

use brew_core::Plant;
use brew_core::piping::{LineRow, line_list};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    data_display::{Badge, Tone},
    forms::Input,
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::app::PlantWindow;
use crate::app::pipe_edit::LINE_FILTER;
use crate::views::act_cx;
use crate::views::form::{self, Submit};

const COLUMNS: [(&str, f32); 13] = [
    ("Designación", 200.0),
    ("De", 120.0),
    ("A", 120.0),
    ("Servicio", 110.0),
    ("Clase", 80.0),
    ("DN", 50.0),
    ("DI mm", 60.0),
    ("Largo mm", 80.0),
    ("Codos", 55.0),
    ("ΣK", 55.0),
    ("Vol. L", 60.0),
    ("Diseño", 130.0),
    ("Problemas", 100.0),
];

fn compare(a: &LineRow, b: &LineRow, column: usize) -> std::cmp::Ordering {
    match column {
        1 => a.from.cmp(&b.from),
        2 => a.to.cmp(&b.to),
        3 => a.service.cmp(&b.service),
        4 => a.class.cmp(&b.class),
        5 => a.dn.cmp(&b.dn),
        6 => a.id_mm.total_cmp(&b.id_mm),
        7 => a.length_mm.total_cmp(&b.length_mm),
        8 => a.elbows.cmp(&b.elbows),
        9 => a.k_sum.total_cmp(&b.k_sum),
        10 => a.volume_l.total_cmp(&b.volume_l),
        11 => a.design.cmp(&b.design),
        12 => (a.errors, a.warnings).cmp(&(b.errors, b.warnings)),
        _ => a.designation.cmp(&b.designation),
    }
}

fn cells(r: &LineRow) -> [String; 12] {
    [
        r.designation.clone(),
        r.from.clone(),
        r.to.clone(),
        r.service.clone(),
        r.class.clone(),
        r.dn.to_string(),
        format!("{:.1}", r.id_mm),
        format!("{:.0}", r.length_mm),
        r.elbows.to_string(),
        format!("{:.2}", r.k_sum),
        format!("{:.2}", r.volume_l),
        r.design.clone(),
    ]
}

pub fn line_list_sheet(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let query = w.form.text(LINE_FILTER, cx).to_lowercase();
    let mut rows: Vec<LineRow> = line_list(&plant.project)
        .into_iter()
        .filter(|r| {
            query.is_empty()
                || format!(
                    "{} {} {} {} {}",
                    r.designation, r.from, r.to, r.service, r.class
                )
                .to_lowercase()
                .contains(&query)
        })
        .collect();
    let sort = w.form.pipe.sort;
    let (column, down) = sort.unwrap_or((0, false));
    rows.sort_by(|a, b| {
        let o = compare(a, b, column);
        if down { o.reverse() } else { o }
    });
    let head = COLUMNS.iter().enumerate().map(|(i, (name, width))| {
        let mark = match sort {
            Some((c, true)) if c == i => " ↓",
            Some((c, false)) if c == i => " ↑",
            _ => "",
        };
        div().w(px(*width)).flex_none().child(
            Button::new(("lista-orden", i), format!("{name}{mark}"))
                .variant(ButtonVariant::Ghost)
                .on_click(act_cx(this, move |w, _| {
                    w.form.pipe.sort = Some(match w.form.pipe.sort {
                        Some((c, d)) if c == i => (i, !d),
                        _ => (i, false),
                    });
                })),
        )
    });
    let lines = rows.iter().map(|r| {
        let (open, pick, this2) = (r.id.clone(), r.id.clone(), this.clone());
        let problems = match (r.errors, r.warnings) {
            (0, 0) => Badge::new("OK").tone(Tone::Success),
            (0, n) => Badge::new(format!("{n} aviso(s)")).tone(Tone::Warning),
            (n, _) => Badge::new(format!("{n} error(es)")).tone(Tone::Danger),
        };
        div()
            .id(gpui::SharedString::from(format!("lista-{}", r.id)))
            .flex()
            .items_center()
            .py_1()
            .border_b_1()
            .border_color(colors.border)
            .text_sm()
            .hover(|s| s.bg(colors.surface))
            .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                if e.click_count == 2 {
                    let id = open.clone();
                    this2.update(cx, |w, cx| {
                        w.open_line(id, cx);
                        cx.notify();
                    });
                }
            })
            .children(cells(r).into_iter().zip(COLUMNS).map(|(text, (_, width))| {
                div().w(px(width)).flex_none().px_2().truncate().child(text)
            }))
            .child(
                div()
                    .w(px(COLUMNS[12].1))
                    .flex_none()
                    .px_2()
                    .child(problems),
            )
            .child(
                IconButton::new(format!("lista-editar-{}", r.id), IconName::Pencil)
                    .tooltip("Editar la línea")
                    .variant(ButtonVariant::Ghost)
                    .on_click(act_cx(this, move |w, cx| w.open_line(pick.clone(), cx))),
            )
    });
    let total: f64 = rows.iter().map(|r| r.length_mm).sum::<f64>() / 1000.0;
    let volume: f64 = rows.iter().map(|r| r.volume_l).sum();
    let table = form::section(
        "Líneas",
        "Doble clic en una fila o el lápiz para editarla.",
        cx,
    )
    .child(
        div()
            .w(px(360.0))
            .children(w.form.field(LINE_FILTER).map(Input::new)),
    )
    .child(form::fact(
        "Total",
        format!(
            "{} líneas · {total:.1} m · {volume:.1} L retenidos",
            rows.len()
        ),
        cx,
    ))
    .child(
        div().id("lista-lineas-tabla").overflow_x_scroll().child(
            div()
                .flex()
                .flex_col()
                .min_w(px(1300.0))
                .child(
                    div()
                        .flex()
                        .border_b_1()
                        .border_color(colors.border)
                        .text_xs()
                        .children(head),
                )
                .children(lines),
        ),
    );
    form::sheet(
        "pagina-lista-lineas",
        "Lista de líneas".into(),
        "Todas las tuberías de fluido con su especificación normalizada.",
        vec![table.into_any_element()],
        Submit {
            label: "Exportar CSV",
            run: |w, cx| w.export_lines(cx),
            allowed: true,
            blocked: None,
            notice: w.status.clone(),
            extra: vec![(
                "Especificaciones de tubería",
                ButtonVariant::Outline,
                true,
                |w, cx| w.open_class(None, cx),
            )],
        },
        this,
        cx,
    )
}
