//! Proyectos y plantillas del espacio de trabajo: el abierto, la lista (abrir, duplicar,
//! archivar), las plantillas para empezar uno nuevo, guardar como plantilla e importar o
//! exportar `.brew.json`.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    forms::Input,
    primitives::IconName,
    theme::ActiveTheme,
    typography::Heading,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder,
};

use super::{act, act_cx};
use crate::app::PlantWindow;
use crate::app::store_form::PROJECT_NAME;

pub fn projects(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> impl IntoElement {
    let colors = &cx.theme().colors;
    let muted = |t: String| div().text_xs().text_color(colors.fg_muted).child(t);
    let Some(db) = &w.db else {
        return div()
            .id("proyectos")
            .flex()
            .flex_col()
            .gap_2()
            .child(muted(format!(
                "Abriste un archivo suelto ({}). Sin argumento, la app abre la base del espacio de trabajo: {}",
                w.path,
                brew_db::default_path().display()
            )));
    };
    let ws = db.ws.borrow();
    let rows = ws.projects(true).unwrap_or_default();
    let templates = ws.templates().unwrap_or_default();
    let current = db.project_id.clone();
    let list = rows.into_iter().map(|r| {
        let open = current == r.id;
        let (a, b, c) = (r.id.clone(), r.id.clone(), r.id.clone());
        let archived = r.archived;
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .when(archived, |d| d.opacity(0.6))
                    .child(div().text_sm().child(if open {
                        format!("● {}", r.name)
                    } else {
                        r.name.clone()
                    }))
                    .child(muted(format!(
                        "{} · {}{}",
                        if r.kind.is_empty() {
                            "Sin tipo"
                        } else {
                            &r.kind
                        },
                        r.updated,
                        if archived { " · archivado" } else { "" }
                    ))),
            )
            .child(
                IconButton::new(format!("abrir-{}", r.id), IconName::FolderOpen)
                    .variant(ButtonVariant::Ghost)
                    .tooltip("Abrir")
                    .disabled(open)
                    .on_click(act_cx(&this, move |w, cx| w.open_project(&a, cx))),
            )
            .child(
                IconButton::new(format!("duplicar-{}", r.id), IconName::Copy)
                    .variant(ButtonVariant::Ghost)
                    .tooltip("Duplicar")
                    .on_click(act(&this, move |w| w.duplicate_project(&b))),
            )
            .child(
                Button::new(
                    format!("archivar-{}", r.id),
                    if archived { "Restaurar" } else { "Archivar" },
                )
                .variant(ButtonVariant::Ghost)
                .on_click(act(&this, move |w| w.archive_project(&c, !archived))),
            )
    });
    let starts = templates.into_iter().map(|t| {
        let id = t.id.clone();
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(div().text_sm().child(format!(
                        "{}{}",
                        t.name,
                        if t.builtin { "" } else { " · propia" }
                    )))
                    .child(muted(format!("{} · {}", t.kind, t.description))),
            )
            .child(
                IconButton::new(format!("nuevo-{}", t.id), IconName::Plus)
                    .variant(ButtonVariant::Ghost)
                    .tooltip("Nuevo proyecto con esta plantilla")
                    .on_click(act_cx(&this, move |w, cx| w.new_from_template(&id, cx))),
            )
    });
    div()
        .id("proyectos")
        .flex()
        .flex_col()
        .gap_2()
        .overflow_y_scroll()
        .child(muted(format!("Base: {}", brew_db::default_path().display())))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .child(
                    Button::new("guardar-base", "Guardar")
                        .icon(IconName::Save)
                        .variant(ButtonVariant::Primary)
                        .on_click(act(&this, |w| w.save())),
                )
                .child(
                    Button::new("importar", "Importar .brew.json")
                        .variant(ButtonVariant::Outline)
                        .on_click(act_cx(&this, |w, cx| w.import_project(true, false, cx))),
                )
                .child(
                    Button::new("importar-paquete", "Importar .brewproj")
                        .variant(ButtonVariant::Outline)
                        .on_click(act_cx(&this, |w, cx| w.import_project(true, true, cx))),
                )
                .child(
                    Button::new("exportar", "Exportar .brew.json")
                        .variant(ButtonVariant::Outline)
                        .on_click(act_cx(&this, |w, cx| w.export_project(false, cx))),
                )
                .child(
                    Button::new("exportar-paquete", "Exportar como carpeta .brewproj")
                        .variant(ButtonVariant::Outline)
                        .on_click(act_cx(&this, |w, cx| w.export_project(true, cx))),
                ),
        )
        .child(Heading::h5("Proyectos"))
        .children(list)
        .child(Heading::h5("Plantillas"))
        .child(muted(
            "El nombre de abajo se usa al crear un proyecto o al guardar el abierto como plantilla.".into(),
        ))
        .children(w.form.field(PROJECT_NAME.0).map(Input::new))
        .child(
            Button::new("guardar-plantilla", "Guardar el abierto como plantilla")
                .variant(ButtonVariant::Outline)
                .on_click(act_cx(&this, |w, cx| w.save_as_template(cx))),
        )
        .children(starts)
}
