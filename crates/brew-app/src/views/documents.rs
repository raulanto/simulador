//! Barra de pestañas del área central, como un editor de código: el plano fijado primero y luego
//! una pestaña por alta o edición abierta. Clic para cambiar, ✕ o clic central para cerrar, menú
//! con clic derecho (cerrar, cerrar otras, cerrar todas) y arrastrar para reordenar.

use ely_gpui_component::{
    menus::{ContextMenu, Menu, MenuItem},
    navigation::{EditorTab, EditorTabs},
    primitives::IconName,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled};

use crate::app::PlantWindow;
use crate::app::documents::PLAN;
use crate::app::store_form::Sheet;

fn update(this: &Entity<PlantWindow>, cx: &mut App, f: impl FnOnce(&mut PlantWindow)) {
    this.update(cx, |w, cx| {
        f(w);
        cx.notify();
    })
}

pub fn document_tabs(w: &PlantWindow, this: Entity<PlantWindow>) -> impl IntoElement {
    let (one, others, all) = (this.clone(), this.clone(), this.clone());
    let active = w.form.sheet;
    let items = Menu::new()
        .item(
            MenuItem::new("Cerrar")
                .disabled(active.is_none())
                .on_click(move |_, cx| update(&one, cx, PlantWindow::close_active)),
        )
        .item(
            MenuItem::new("Cerrar las otras")
                .on_click(move |_, cx| update(&others, cx, |w| w.close_others(active))),
        )
        .item(
            MenuItem::new("Cerrar todas")
                .on_click(move |_, cx| update(&all, cx, |w| w.close_others(None))),
        );
    let tabs = std::iter::once(
        EditorTab::new(PLAN, "Plano")
            .icon(IconName::Map)
            .pinned(true),
    )
    .chain(w.form.open.iter().map(|s| {
        EditorTab::new(s.id(), w.sheet_title(*s))
            .icon(s.icon())
            .dirty(w.is_dirty(*s))
    }));
    let selected = w.form.sheet.map_or(PLAN, Sheet::id);
    let (pick, close, menu, order) = (this.clone(), this.clone(), this.clone(), this);
    let strip = EditorTabs::new("documentos", tabs)
        .selected(selected)
        .on_select(move |id, _, cx| {
            let sheet = Sheet::from_id(id);
            update(&pick, cx, |w| w.form.sheet = sheet);
        })
        .on_close(move |id, _, cx| {
            if let Some(s) = Sheet::from_id(id) {
                update(&close, cx, |w| w.request_close(s));
            }
        })
        // El plano está fijado: su pin no lo suelta.
        .on_pin(|_, _, _| {})
        // Clic derecho: la pestaña pasa a activa y el menú actúa sobre ella.
        .on_context(move |id, at, _, cx| {
            let sheet = Sheet::from_id(id);
            update(&menu, cx, |w| {
                w.form.sheet = sheet;
                let n = w.form.tab_menu.map_or(1, |(n, _)| n + 1);
                w.form.tab_menu = Some((n, at));
            });
        })
        .on_reorder(move |from, to, _, cx| {
            update(&order, cx, |w| w.move_tab(from, to));
        });
    ContextMenu::new("menu-documentos", items)
        .manual(w.form.tab_menu)
        .w_full()
        .child(strip)
}
