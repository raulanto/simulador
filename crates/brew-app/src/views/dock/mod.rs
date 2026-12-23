//! Panel inferior como el de una terminal: grupos lado a lado, cada uno con sus pestañas, un
//! «+» para abrir vistas, dividir, cerrar, maximizar y ocultar.

mod design_problems;
mod instruments;
mod sensors;
mod store;
mod terminal;

use brew_core::Plant;
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    forms::Input,
    menus::{DropdownMenu, Menu, MenuItem},
    primitives::{Icon, IconName},
    theme::ActiveTheme,
};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder,
};

use super::console::{Which, console};
use super::{act, alerts};
use crate::app::PlantWindow;
use crate::app::dock::{Dock, Group, Tab, ViewKind};

pub fn dock(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = cx.theme().colors.clone();
    let last = w.dock.groups.len().saturating_sub(1);
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .children(w.dock.groups.iter().enumerate().map(|(gi, g)| {
            let focused = gi == w.dock.focus;
            div()
                .id(("grupo-panel", gi))
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .when(gi > 0, |d| d.border_l_1().border_color(colors.border))
                .on_mouse_down(gpui::MouseButton::Left, {
                    let this = this.clone();
                    move |_, _, cx| {
                        this.update(cx, |w, cx| {
                            if w.dock.focus != gi {
                                w.dock.focus = gi;
                                cx.notify();
                            }
                        })
                    }
                })
                .child(header(&w.dock, gi, g, focused, gi == last, &this, cx))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .p_2()
                        .gap_2()
                        .children(g.tabs.get(g.active).map(|t| body(w, plant, t, &this, cx))),
                )
                .into_any_element()
        }))
}

/// Pestañas del grupo y sus acciones; el último grupo lleva además maximizar y ocultar.
fn header(
    d: &Dock,
    gi: usize,
    g: &Group,
    focused: bool,
    last: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = cx.theme().colors.clone();
    let tabs = g.tabs.iter().enumerate().map(|(ti, t)| {
        let on = ti == g.active;
        let id = t.id;
        div()
            .id(("pestana", t.id as usize))
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .pl_2()
            .text_sm()
            .border_b_2()
            .border_color(if on && focused {
                colors.accent
            } else {
                gpui::transparent_black()
            })
            .text_color(if on { colors.fg } else { colors.fg_muted })
            .cursor_pointer()
            .on_click(act(this, move |w| w.dock.pick(gi, ti)))
            .child(Icon::new(t.kind.icon()))
            .child(d.title(t))
            .child(
                IconButton::new(("cerrar-pestana", t.id as usize), IconName::X)
                    .variant(ButtonVariant::Ghost)
                    .tooltip("Cerrar la pestaña")
                    .on_click(act(this, move |w| {
                        if w.dock.close(id) {
                            w.dock = Dock::default();
                            w.show_bottom = false;
                        }
                    })),
            )
            .into_any_element()
    });
    let open = ViewKind::ALL.iter().fold(Menu::new(), |m, kind| {
        let (this, kind) = (this.clone(), *kind);
        m.item(
            MenuItem::new(kind.title())
                .icon(kind.icon())
                .on_click(move |_, cx| {
                    this.update(cx, |w, cx| {
                        w.dock.focus = gi;
                        w.dock.open(kind);
                        cx.notify();
                    })
                }),
        )
    });
    let max = (d.max, this.clone());
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .px_1()
        .border_b_1()
        .border_color(colors.border)
        .child(
            div()
                .id(("pestanas", gi))
                .flex()
                .flex_1()
                .min_w_0()
                .overflow_x_scroll()
                .gap_1()
                .children(tabs),
        )
        .child(
            DropdownMenu::new(("abrir-vista", gi), "", open)
                .icon(IconName::Plus)
                .variant(ButtonVariant::Ghost),
        )
        .child(
            IconButton::new(("dividir", gi), IconName::Columns2)
                .variant(ButtonVariant::Ghost)
                .tooltip("Dividir: abre la misma vista al lado (Ctrl+Mayús+5)")
                .on_click(act(this, move |w| {
                    w.dock.focus = gi;
                    w.dock.split_active();
                })),
        )
        .when(d.groups.len() > 1, |row| {
            row.child(
                IconButton::new(("cerrar-grupo", gi), IconName::X)
                    .variant(ButtonVariant::Ghost)
                    .tooltip("Cerrar este grupo")
                    .on_click(act(this, move |w| {
                        w.dock.close_group(gi);
                    })),
            )
        })
        .when(last, |row| {
            row.child(
                IconButton::new(
                    "maximizar-abajo",
                    if max.0 {
                        IconName::Minimize2
                    } else {
                        IconName::Maximize2
                    },
                )
                .variant(ButtonVariant::Ghost)
                .tooltip(if max.0 {
                    "Restaurar el tamaño del panel"
                } else {
                    "Maximizar el panel"
                })
                .on_click(act(&max.1, |w| w.dock.max = !w.dock.max)),
            )
            .child(
                IconButton::new("cerrar-abajo", IconName::ChevronDown)
                    .variant(ButtonVariant::Ghost)
                    .tooltip("Ocultar el panel (Ctrl+J)")
                    .on_click(act(this, |w| w.show_bottom = false)),
            )
        })
}

fn body(
    w: &PlantWindow,
    plant: &Plant,
    t: &Tab,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    match t.kind {
        ViewKind::Log => log(w, plant, t, this, cx).into_any_element(),
        ViewKind::Alerts => div()
            .id(("alertas", t.id as usize))
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(alerts(plant, this.clone(), cx))
            .into_any_element(),
        ViewKind::Sensors => sensors::sensors(w, plant, t.id, this, cx).into_any_element(),
        ViewKind::Terminal => terminal::terminal(t, this, cx).into_any_element(),
        ViewKind::Movements => store::movements(plant, t, cx).into_any_element(),
        ViewKind::Kpis => store::kpis(plant, t, cx).into_any_element(),
        ViewKind::Requests => store::requests(w, plant, t, this, cx).into_any_element(),
        ViewKind::Instruments => instruments::instruments(plant, t, this, cx).into_any_element(),
        ViewKind::DesignProblems => {
            design_problems::design_problems(plant, t.id, this, cx).into_any_element()
        }
    }
}

/// Bitácora general con buscador (texto o tag), filtro, pausa, limpiar y copiar al hacer clic.
fn log(
    w: &PlantWindow,
    plant: &Plant,
    t: &Tab,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let query = t
        .fields
        .as_ref()
        .map(|f| f.text.read(cx).text().to_lowercase())
        .unwrap_or_default();
    let cleared = t.cleared;
    // Lo leído de la base con «Anteriores» va primero (otra sesión puede repetir `seq`).
    let query = &query;
    let shown = move |e: &&brew_core::Event| {
        query.is_empty()
            || e.message().to_lowercase().contains(query)
            || e.source_id.0.to_lowercase().contains(query)
    };
    let older = w
        .older_log()
        .iter()
        .filter(move |e| cleared.is_none() && shown(e));
    let events = older.chain(
        plant
            .log()
            .all()
            .iter()
            .filter(move |e| cleared.is_none_or(|c| e.seq > c) && shown(e)),
    );
    let last_seq = plant.log().all().last().map_or(0, |e| e.seq);
    let id = t.id;
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .child(console(
            Which::Tab(id),
            div()
                .flex()
                .font_weight(gpui::FontWeight::NORMAL)
                .items_center()
                .gap_2()
                .children(t.fields.as_ref().map(|f| {
                    div().flex_1().child(
                        Input::new(&f.text)
                            .prefix(Icon::new(IconName::Search))
                            .clearable(),
                    )
                }))
                .when(w.has_older_log(), |row| {
                    row.child(
                        IconButton::new(("anteriores", id as usize), IconName::History)
                            .variant(ButtonVariant::Ghost)
                            .tooltip("Cargar eventos anteriores desde la base")
                            .on_click(act(this, |w| w.load_older_log())),
                    )
                })
                .child(
                    IconButton::new(("limpiar", id as usize), IconName::Eraser)
                        .variant(ButtonVariant::Ghost)
                        .tooltip("Limpiar la vista (la bitácora se conserva)")
                        .on_click(act(this, move |w| {
                            if let Some(t) = w.dock.find(id) {
                                t.cleared = Some(last_seq);
                            }
                        })),
                ),
            t.log,
            plant,
            events,
            this.clone(),
            cx,
        ))
}
