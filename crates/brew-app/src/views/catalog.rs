//! Catálogo de componentes del proyecto: un clic agrega uno en el centro del plano; el lápiz lo
//! abre en el editor de abajo (nombre, categoría, prefijo, tamaño, potencia, puertos y el
//! modelo de simulación que usa el motor).

use brew_core::{CATALOG, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    forms::Input,
    menus::{DropdownMenu, Menu, MenuItem},
    primitives::IconName,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use super::{act, act_cx};
use crate::app::PlantWindow;
use crate::app::store_form::COMPONENT;

pub fn catalog(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let can_edit = plant.can(&w.user, Permission::EditPlan);
    let mut categories: Vec<&str> = p.catalog.iter().map(|t| t.category.as_str()).collect();
    categories.dedup();
    categories.sort();
    categories.dedup();
    let groups = categories.into_iter().map(|cat| {
        let rows = p.catalog.iter().filter(|t| t.category == cat).map(|t| {
            let (add, pick) = (t.id.clone(), t.id.clone());
            let editing = w.form.component.as_ref() == Some(&t.id);
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    Button::new(
                        format!("cat-{}", t.id),
                        format!("{} ({})", t.name, t.prefix),
                    )
                    .variant(ButtonVariant::Ghost)
                    .full_width()
                    .on_click(act(&this, move |w| w.add_from_catalog(add.clone()))),
                )
                .child(
                    IconButton::new(format!("cat-editar-{}", t.id), IconName::Pencil)
                        .variant(if editing {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .tooltip("Editar este tipo")
                        .on_click(act_cx(&this, move |w, cx| {
                            w.pick_component(Some(pick.clone()), cx)
                        })),
                )
        });
        div()
            .flex()
            .flex_col()
            .child(
                div().text_xs().text_color(colors.fg_muted).child(
                    if cat.is_empty() {
                        "Sin categoría"
                    } else {
                        cat
                    }
                    .to_string(),
                ),
            )
            .children(rows)
    });
    let model = w.form.model.unwrap_or(brew_core::EquipmentKind::Tank);
    let models = CATALOG.iter().fold(Menu::new(), |menu, e| {
        let (this, kind) = (this.clone(), e.kind);
        menu.item(MenuItem::new(kind.label()).on_click(move |_, cx| {
            this.update(cx, |w, cx| {
                w.form.model = Some(kind);
                cx.notify();
            })
        }))
    });
    let title = match &w.form.component {
        Some(id) => format!(
            "Editar «{}»",
            p.component(id).map_or(id.0.as_str(), |t| t.name.as_str())
        ),
        None => "Tipo nuevo".into(),
    };
    let fields = COMPONENT
        .iter()
        .filter_map(|(k, _)| w.form.field(k).map(Input::new));
    div()
        .id("catalogo")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .gap_2()
        .overflow_y_scroll()
        .children(groups)
        .child(Heading::h5(title))
        .child(
            div()
                .text_xs()
                .text_color(colors.fg_muted)
                .child("Modelo de simulación: la física que usa el motor para este tipo."),
        )
        .child(
            DropdownMenu::new("tipo-modelo", model.label(), models)
                .icon(IconName::Cpu)
                .variant(ButtonVariant::Outline),
        )
        .children(fields)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .child(
                    Button::new("tipo-guardar", "Guardar tipo")
                        .variant(ButtonVariant::Primary)
                        .disabled(!can_edit)
                        .on_click(act_cx(&this, |w, cx| w.save_component(cx))),
                )
                .child(
                    Button::new("tipo-nuevo", "Nuevo")
                        .variant(ButtonVariant::Outline)
                        .on_click(act_cx(&this, |w, cx| w.pick_component(None, cx))),
                )
                .child(
                    Button::new("tipo-duplicar", "Duplicar")
                        .variant(ButtonVariant::Outline)
                        .disabled(w.form.component.is_none())
                        .on_click(act_cx(&this, |w, cx| w.duplicate_component(cx))),
                )
                .child(
                    Button::new("tipo-borrar", "Borrar")
                        .variant(ButtonVariant::Danger)
                        .disabled(!can_edit || w.form.component.is_none())
                        .on_click(act_cx(&this, |w, cx| w.remove_component(cx))),
                ),
        )
}
