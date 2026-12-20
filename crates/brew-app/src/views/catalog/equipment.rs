//! Equipos del catálogo: un clic agrega uno en el centro del plano; el lápiz lo
//! abre en el editor de abajo (nombre, categoría, prefijo, tamaño, potencia, puertos y el
//! modelo de simulación que usa el motor), más la ficha de diseño de su clase.

use brew_core::{CATALOG, ClassGroup, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    forms::Input,
    menus::{DropdownMenu, Menu, MenuItem},
    primitives::IconName,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::design_sheet::design_sheet;
use crate::app::PlantWindow;
use crate::app::store_form::COMPONENT;
use crate::views::{act, act_cx};

pub fn equipment(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let can_edit = plant.can(&w.user, Permission::EditPlan);
    // Agrupados por clase ISO 14224; la categoría propia del tipo se ve si dice otra cosa.
    let groups = ClassGroup::ALL.into_iter().filter_map(|g| {
        let of_group: Vec<_> = p
            .catalog
            .iter()
            .filter(|t| t.class().group() == g)
            .collect();
        if of_group.is_empty() {
            return None;
        }
        let rows = of_group.into_iter().map(|t| {
            let own = !t.category.is_empty()
                && t.category != t.class().label()
                && t.category != g.label();
            let label = if own {
                format!("{} ({}) · {}", t.name, t.prefix, t.category)
            } else {
                format!("{} ({})", t.name, t.prefix)
            };
            let (add, pick) = (t.id.clone(), t.id.clone());
            let editing = w.form.component.as_ref() == Some(&t.id);
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    Button::new(format!("cat-{}", t.id), label)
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
        Some(
            div()
                .flex()
                .flex_col()
                .child(div().text_xs().text_color(colors.fg_muted).child(g.label()))
                .children(rows),
        )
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
    let design = design_sheet(w, model, &this, cx);
    div()
        .flex()
        .flex_col()
        .gap_2()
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
        .children(design)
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
