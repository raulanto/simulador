//! Piezas de cada proyecto en la lista: su menú de acciones, sus cuentas y sus insignias.

use brew_db::ProjectRow;
use ely_gpui_component::{
    data_display::{Badge, Tone},
    menus::{Menu, MenuItem, OverflowMenu},
    primitives::IconName,
};
use gpui::{Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::home::Dialog;

pub fn menu(r: &ProjectRow, this: &Entity<PlantWindow>) -> OverflowMenu {
    let item =
        |label: &str,
         icon,
         f: fn(&mut PlantWindow, &ProjectRow, &mut gpui::Context<PlantWindow>)| {
            let (this, row) = (this.clone(), r.clone());
            MenuItem::new(label.to_string())
                .icon(icon)
                .on_click(move |_, cx| {
                    this.update(cx, |w, cx| {
                        f(w, &row, cx);
                        cx.notify();
                    })
                })
        };
    let menu = Menu::new()
        .item(item("Abrir", IconName::FolderOpen, |w, r, cx| {
            w.enter_project(&r.id, cx)
        }))
        .item(item("Duplicar", IconName::Copy, |w, r, _| {
            w.duplicate_project(&r.id)
        }))
        .item(item("Renombrar", IconName::Pencil, |w, r, cx| {
            w.ask(
                Dialog::Rename {
                    id: r.id.clone(),
                    name: r.name.clone(),
                },
                cx,
            )
        }))
        .item(item(
            "Configuración del proyecto",
            IconName::Settings,
            |w, r, cx| {
                w.enter_project(&r.id, cx);
                w.screen = crate::app::Screen::Welcome;
                w.open_settings();
            },
        ))
        .item(item(
            "Exportar .brew.json",
            IconName::Download,
            |w, r, cx| w.export_from_home(&r.id, false, cx),
        ))
        .item(item(
            "Exportar como carpeta .brewproj",
            IconName::Download,
            |w, r, cx| w.export_from_home(&r.id, true, cx),
        ))
        .item(if r.archived {
            item("Restaurar", IconName::Archive, |w, r, _| {
                w.archive_project(&r.id, false)
            })
        } else {
            item("Archivar", IconName::Archive, |w, r, _| {
                w.archive_project(&r.id, true)
            })
        })
        .separator()
        .item(item("Borrar…", IconName::Trash2, |w, r, cx| {
            w.ask(
                Dialog::Delete {
                    id: r.id.clone(),
                    name: r.name.clone(),
                },
                cx,
            )
        }));
    OverflowMenu::new(format!("mas-{}", r.id), menu)
}

pub fn counts(r: &ProjectRow) -> String {
    let s = &r.summary;
    format!(
        "{} equipos · {} sensores · {} materiales · {} secuencias",
        s.equipment, s.sensors, s.materials, s.sequences
    )
}

pub fn badges(r: &ProjectRow) -> impl IntoElement {
    let real = r.summary.mode == "Real";
    div()
        .flex()
        .gap_1()
        .child(if r.archived {
            Badge::new("Archivado").tone(Tone::Neutral)
        } else {
            Badge::new("Activo").tone(Tone::Success)
        })
        .child(
            Badge::new(if real { "Real" } else { "Prueba" }).tone(if real {
                Tone::Warning
            } else {
                Tone::Info
            }),
        )
}
