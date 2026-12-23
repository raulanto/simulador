//! «Configuración de la aplicación»: categorías a la izquierda, ajustes a la derecha en un
//! área desplazable, buscador y modo simple o avanzado. Cada control sale del registro
//! (`app::prefs::DEFS`); los de información los pinta `info.rs` por su id.

mod info;

pub use info::INFO;

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    data_display::{Badge, Tone},
    forms::{Choice, SearchInput, Select, Switch},
    layout::ScrollArea,
    primitives::IconName,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, SharedString, Styled, div, px};

use crate::app::PlantWindow;
use crate::app::prefs::{self, Category, Def, Kind, Level, Value};
use crate::views::act_cx;

pub fn prefs(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let ui = &w.prefs_ui;
    let query = w.form.text("prefs-buscar", cx);
    let header = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_3()
        .child(
            div()
                .flex_1()
                .min_w(px(260.0))
                .child(Heading::h2("Configuración de la aplicación"))
                .child(div().text_sm().text_color(colors.fg_muted).child(
                    "Vale para todos los proyectos. Lo de un proyecto está en «Configuración del proyecto».",
                )),
        )
        .children(w.form.field("prefs-buscar").map(|f| {
            div()
                .w(px(260.0))
                .child(SearchInput::new("prefs-busqueda", f))
        }))
        .child(mode(w, &this, cx))
        .child(
            Button::new("prefs-volver", "Volver")
                .variant(ButtonVariant::Ghost)
                .on_click(act_cx(&this, |w, _| w.close_prefs())),
        );
    let shown: Vec<&Def> = if query.is_empty() {
        prefs::DEFS
            .iter()
            .filter(|d| d.category == ui.category && (ui.advanced || d.level == Level::Basic))
            .collect()
    } else {
        prefs::search(&query)
    };
    let title = if query.is_empty() {
        ui.category.label().to_string()
    } else {
        format!("Resultados de «{query}»")
    };
    let resettable = query.is_empty()
        && prefs::DEFS.iter().any(|d| {
            d.category == ui.category && d.kind != Kind::Info && !w.prefs.is_default(d.id)
        });
    let category = ui.category;
    let content = div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().child(Heading::h3(title)))
                .children(resettable.then(|| {
                    Button::new("prefs-restablecer-categoria", "Restablecer esta categoría")
                        .variant(ButtonVariant::Ghost)
                        .on_click(act_cx(&this, move |w, _| w.reset_pref_category(category)))
                })),
        )
        .children(
            ui.message
                .clone()
                .map(|m| div().text_sm().text_color(colors.fg_muted).child(m)),
        )
        .children(shown.is_empty().then(|| {
            div()
                .text_sm()
                .text_color(colors.fg_muted)
                .child("Ningún ajuste coincide.")
        }))
        .children(shown.into_iter().map(|d| row(w, d, &this, cx)));
    div()
        .flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .child(div().flex_none().px_8().pt_6().pb_4().child(header))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .border_t_1()
                .border_color(colors.border)
                .child(nav(w, &this, cx))
                .child(
                    ScrollArea::new("prefs-contenido")
                        .vertical()
                        .shadows()
                        .flex_1()
                        .min_h_0()
                        .child(div().max_w(px(860.0)).px_8().py_6().child(content)),
                ),
        )
}

/// Interruptor «Avanzado» y, apagado, cuántos ajustes avanzados no están en su predeterminado.
fn mode(w: &PlantWindow, this: &Entity<PlantWindow>, _cx: &App) -> AnyElement {
    let n = w.prefs.advanced_changed();
    let set = this.clone();
    div()
        .flex()
        .items_center()
        .gap_2()
        .children((!w.prefs_ui.advanced && n > 0).then(|| {
            Badge::new(if n == 1 {
                "1 ajuste avanzado activo".to_string()
            } else {
                format!("{n} ajustes avanzados activos")
            })
            .tone(Tone::Warning)
        }))
        .child(
            Switch::new("prefs-avanzado", w.prefs_ui.advanced)
                .label("Avanzado")
                .on_change(move |on, _, cx| {
                    set.update(cx, |w, cx| {
                        w.prefs_ui.advanced = on;
                        if !on && w.prefs_ui.category.advanced() {
                            w.prefs_ui.category = Category::Appearance;
                        }
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}

fn nav(w: &PlantWindow, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let ui = &w.prefs_ui;
    let all = Category::ALL
        .into_iter()
        .filter(|c| ui.advanced || !c.advanced());
    let confirm = ui.confirm == Some("todo");
    div()
        .flex_none()
        .w(px(220.0))
        .p_3()
        .flex()
        .flex_col()
        .gap_1()
        .border_r_1()
        .border_color(cx.theme().colors.border)
        .children(all.map(|c| {
            Button::new(SharedString::from(format!("prefs-cat-{c:?}")), c.label())
                .variant(if c == ui.category {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(act_cx(this, move |w, cx| {
                    w.prefs_ui.category = c;
                    w.prefs_ui.message = None;
                    w.form.clear(&["prefs-buscar"], cx);
                }))
        }))
        .child(div().flex_1())
        .child(if confirm {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_xs().child(
                    "¿Todos los ajustes de la app a su predeterminado? No toca proyectos ni datos.",
                ))
                .child(
                    div()
                        .flex()
                        .gap_1()
                        .child(
                            Button::new("prefs-todo-si", "Restablecer")
                                .variant(ButtonVariant::Danger)
                                .on_click(act_cx(this, |w, _| {
                                    w.prefs_ui.confirm = None;
                                    w.reset_all_prefs();
                                })),
                        )
                        .child(
                            Button::new("prefs-todo-no", "Cancelar")
                                .variant(ButtonVariant::Ghost)
                                .on_click(act_cx(this, |w, _| w.prefs_ui.confirm = None)),
                        ),
                )
                .into_any_element()
        } else {
            Button::new("prefs-todo", "Restablecer todo")
                .variant(ButtonVariant::Ghost)
                .on_click(act_cx(this, |w, _| w.prefs_ui.confirm = Some("todo")))
                .into_any_element()
        })
        .into_any_element()
}

/// Un ajuste: nombre, ayuda, nivel y su control, con «restablecer» si cambió.
fn row(w: &PlantWindow, d: &'static Def, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let control: AnyElement = match (d.kind, w.prefs.get(d.id)) {
        (Kind::Toggle, Some(Value::Bool(on))) => {
            let this = this.clone();
            Switch::new(SharedString::from(format!("prefs-{}", d.id)), on)
                .on_change(move |v, _, cx| {
                    this.update(cx, |w, cx| {
                        w.set_pref(d.id, Value::Bool(v));
                        cx.notify();
                    })
                })
                .into_any_element()
        }
        (Kind::Choice(opts), Some(Value::Text(v))) => {
            let this = this.clone();
            Select::new(
                SharedString::from(format!("prefs-{}", d.id)),
                opts.iter().map(|(k, l)| Choice::new(*k, *l)),
            )
            .selected(v)
            .on_change(move |v: &SharedString, _, cx| {
                let v = v.to_string();
                this.update(cx, |w, cx| {
                    w.set_pref(d.id, Value::Text(v));
                    cx.notify();
                })
            })
            .into_any_element()
        }
        _ if INFO.contains(&d.id) => info::control(w, d.id, this, cx),
        _ => div().into_any_element(),
    };
    let changed = d.kind != Kind::Info && !w.prefs.is_default(d.id);
    let side = d.kind != Kind::Info;
    let text = div()
        .flex_1()
        .min_w(px(240.0))
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(d.name))
                .children((d.level == Level::Advanced).then(|| Badge::new("Avanzado")))
                .children(changed.then(|| {
                    IconButton::new(
                        SharedString::from(format!("prefs-reset-{}", d.id)),
                        IconName::RotateCcw,
                    )
                    .variant(ButtonVariant::Ghost)
                    .tooltip("Volver al predeterminado")
                    .on_click(act_cx(this, move |w, _| w.reset_pref(d.id)))
                })),
        )
        .child(div().text_sm().text_color(colors.fg_muted).child(d.help));
    let body = div()
        .w_full()
        .flex()
        .flex_wrap()
        .gap_3()
        .py_3()
        .border_b_1()
        .border_color(colors.border);
    if side {
        body.items_center()
            .child(text)
            .child(div().flex_none().child(control))
            .into_any_element()
    } else {
        body.flex_col()
            .child(text)
            .child(control)
            .into_any_element()
    }
}
