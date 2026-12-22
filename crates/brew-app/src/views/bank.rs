//! Banco de símbolos: categorías con su cuenta a la izquierda, buscador y tarjetas con el
//! dibujo, el nombre y la categoría en la esquina. Clic en una tarjeta y clic en el plano lo
//! coloca (Esc termina); el botón del catálogo lleva a los tipos de equipo del proyecto.

use brew_core::drawing::library::{SYMBOLS, SymbolCategory, count, search};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::SearchInput,
    primitives::{IconName, Tooltip},
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder, px,
};

use super::act;
use crate::app::bank::SEARCH;
use crate::app::{PlantWindow, Side, Tool};

const ART: (f32, f32) = (64.0, 40.0);

fn category_row(
    w: &PlantWindow,
    c: Option<SymbolCategory>,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let on = w.bank.category == c;
    let label = c.map_or("Todos", |c| c.label());
    let n = c.map_or(SYMBOLS.len(), count);
    let id = c.map_or(99, |c| c as usize);
    div()
        .id(("banco-cat", id))
        .flex()
        .items_center()
        .gap_1()
        .px_1()
        .py(px(2.0))
        .rounded_sm()
        .text_xs()
        .cursor_pointer()
        .when(on, |d| d.bg(colors.accent).text_color(colors.bg))
        .hover(|d| d.bg(colors.hover))
        .child(div().flex_1().truncate().child(label))
        .child(
            div()
                .text_color(if on { colors.bg } else { colors.fg_muted })
                .child(n.to_string()),
        )
        .on_click(act(this, move |w| w.bank.category = c))
}

fn card(
    w: &PlantWindow,
    s: &'static brew_core::drawing::library::Symbol,
    i: usize,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let on = w.tool == Tool::Place(s.key);
    let marks = crate::views::canvas::art::art(s.key, ART.0, ART.1);
    let (ink, bg) = (colors.fg, colors.surface);
    let key = s.key;
    div()
        .id(("banco-simbolo", i))
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .p_1()
        .w(px(96.0))
        .rounded_md()
        .border_1()
        .border_color(if on { colors.accent } else { colors.border })
        .cursor_pointer()
        .hover(|d| d.bg(colors.hover))
        .tooltip(Tooltip::text(format!("{} · {}", s.name, s.en)))
        .child(
            div()
                .absolute()
                .top(px(1.0))
                .right(px(3.0))
                .text_size(px(8.0))
                .text_color(colors.fg_muted)
                .child(s.category.short()),
        )
        .child(
            div()
                .relative()
                .mt_2()
                .w(px(ART.0))
                .h(px(ART.1))
                .child(
                    gpui::canvas(
                        |_, _, _| {},
                        move |at, _, window, _| {
                            crate::views::canvas::symbols::paint(&marks, at, bg, ink, 1.2, window)
                        },
                    )
                    .absolute()
                    .size_full(),
                )
                .children((!s.label.is_empty()).then(|| {
                    div()
                        .absolute()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(9.0))
                        .child(s.label)
                })),
        )
        .child(
            div()
                .w_full()
                .text_center()
                .text_xs()
                .truncate()
                .child(s.name),
        )
        .on_click(act(this, move |w| w.pick_symbol(key)))
}

pub fn bank(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let query = w.form.text(SEARCH, cx);
    let found = search(w.bank.category, &query);
    let shown = found.len();
    let categories = std::iter::once(None)
        .chain(SymbolCategory::ALL.iter().copied().map(Some))
        .map(|c| category_row(w, c, &this, cx));
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .children(w.form.field(SEARCH).map(|f| SearchInput::new("banco-busqueda", f)))
        .child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .gap_2()
                .child(
                    div()
                        .id("banco-categorias")
                        .flex()
                        .flex_col()
                        .w(px(124.0))
                        .flex_none()
                        .overflow_y_scroll()
                        .children(categories),
                )
                .child(
                    div()
                        .id("banco-tarjetas")
                        .flex()
                        .flex_wrap()
                        .content_start()
                        .gap_1()
                        .flex_1()
                        .min_w_0()
                        .overflow_y_scroll()
                        .children(found.into_iter().enumerate().map(|(i, s)| card(w, s, i, &this, cx)))
                        .when(shown == 0, |d| {
                            d.child(div().text_sm().text_color(colors.fg_muted).child("Nada coincide con la búsqueda"))
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_xs()
                .text_color(colors.fg_muted)
                .child(div().flex_1().child(format!(
                    "{shown} símbolos · clic en uno y clic en el plano; un instrumento se monta donde lo sueltas"
                )))
                .child(
                    Button::new("banco-catalogo", "Tipos del catálogo")
                        .icon(IconName::Package)
                        .variant(ButtonVariant::Ghost)
                        .on_click(act(&this, |w| w.side = Side::Catalog)),
                ),
        )
}
