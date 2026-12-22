//! Barra de iconos propia (izquierda y derecha): como `ActivityBar` de Ely, pero con
//! separadores entre grupos, varios elegidos a la vez y desplazamiento cuando no cabe.

use std::rc::Rc;

use ely_gpui_component::{
    data_display::CountBadge,
    primitives::{Icon, IconName, Tooltip},
    theme::{ActiveTheme, IconSize},
};
use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder,
};

/// Un icono de la barra: id, icono, tooltip y cuántos avisos lleva (0 sin insignia).
pub struct Entry {
    pub id: &'static str,
    pub icon: IconName,
    pub label: String,
    pub badge: usize,
}

/// `groups` van arriba con un separador entre cada uno; `footer`, abajo y fijo.
/// `right` pone la marca de elegido en el borde derecho.
pub fn rail(
    id: &'static str,
    groups: Vec<Vec<Entry>>,
    footer: Vec<Entry>,
    selected: &[&str],
    right: bool,
    on_select: impl Fn(&'static str, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let size = theme.rail_width();
    let (fg, subtle, border) = (theme.colors.fg, theme.colors.fg_subtle, theme.colors.border);
    let on = Rc::new(on_select);
    let entry = |e: Entry| {
        let picked = selected.contains(&e.id);
        let group = SharedString::from(format!("barra-{}", e.id));
        let on = on.clone();
        let id = e.id;
        div()
            .id(id)
            .group(group.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(size)
            .cursor_pointer()
            .tooltip(Tooltip::text(e.label))
            .on_click(move |_, _, cx| on(id, cx))
            .child(
                Icon::new(e.icon)
                    .size(IconSize::Lg)
                    .color(if picked { fg } else { subtle })
                    .group_hover_color(group, fg),
            )
            .when(picked, |d| {
                let mark = div().absolute().top_2().bottom_2().border_color(fg);
                d.child(if right {
                    mark.right_0().border_r_2()
                } else {
                    mark.left_0().border_l_2()
                })
            })
            .when(e.badge > 0, |d| {
                d.child(div().absolute().top_1().right_1().child(CountBadge::new(
                    SharedString::from(format!("barra-insignia-{id}")),
                    e.badge,
                )))
            })
    };
    let mut top = div()
        .id(id)
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll();
    for (i, g) in groups.into_iter().enumerate() {
        if i > 0 {
            top = top.child(div().flex_none().mx_3().my_1().h_px().bg(border));
        }
        top = top.children(g.into_iter().map(entry));
    }
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(size)
        .h_full()
        .py_1()
        .bg(theme.colors.surface)
        .child(top)
        .child(
            div()
                .flex()
                .flex_col()
                .children(footer.into_iter().map(entry)),
        )
        .into_any_element()
}
