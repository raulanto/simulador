//! Ajustes de información o con acciones (`Kind::Info`): carpeta de exportación, acomodo de
//! los paneles, base y respaldos, registro de errores y versión. Ninguno borra ni mueve datos.

use std::path::Path;

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, SharedString, Styled, div};

use crate::app::PlantWindow;
use crate::views::act_cx;

/// Los ids de información que se pintan aquí, en el orden del registro (una prueba los cruza).
pub const INFO: [&str; 5] = ["carpeta", "paneles", "base", "registro", "acerca"];

fn mib(bytes: u64) -> String {
    format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
}

fn line(label: &str, value: String, cx: &App) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap_2()
        .text_sm()
        .child(
            div()
                .text_color(cx.theme().colors.fg_muted)
                .child(label.to_string()),
        )
        .child(value)
        .into_any_element()
}

fn button(
    id: impl Into<SharedString>,
    label: &'static str,
    this: &Entity<PlantWindow>,
    f: impl Fn(&mut PlantWindow, &mut gpui::Context<PlantWindow>) + 'static,
) -> AnyElement {
    Button::new(id.into(), label)
        .variant(ButtonVariant::Ghost)
        .on_click(act_cx(this, f))
        .into_any_element()
}

/// Abre la carpeta de `path` en el explorador del sistema.
fn reveal(path: &Path, cx: &App) {
    match path.exists() {
        true => cx.reveal_path(path),
        false => {
            if let Some(dir) = path.parent() {
                cx.open_with_system(dir);
            }
        }
    }
}

pub fn control(w: &PlantWindow, id: &str, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let col = || div().flex().flex_col().gap_2();
    let row = || div().flex().flex_wrap().items_center().gap_2();
    match id {
        "carpeta" => {
            let dir = w.history_ui.export_dir.as_ref().map_or_else(
                || "Sin elegir: se pregunta al exportar".to_string(),
                |p| p.display().to_string(),
            );
            col()
                .child(line("Ahora:", dir, cx))
                .child(
                    row()
                        .child(button(
                            "prefs-carpeta-elegir",
                            "Elegir…",
                            this,
                            |w, cx| w.history_pick_dir(cx),
                        ))
                        .children(w.history_ui.export_dir.is_some().then(|| {
                            button("prefs-carpeta-quitar", "Quitar", this, |w, _| {
                                w.history_ui.export_dir = None
                            })
                        })),
                )
                .into_any_element()
        }
        "paneles" => {
            if w.prefs_ui.confirm == Some("paneles") {
                row()
                    .child(
                        div()
                            .text_sm()
                            .child("¿Restablecer anchos y visibilidad de los paneles?"),
                    )
                    .child(button("prefs-paneles-si", "Restablecer", this, |w, _| {
                        w.prefs_ui.confirm = None;
                        w.reset_panels();
                    }))
                    .child(button("prefs-paneles-no", "Cancelar", this, |w, _| {
                        w.prefs_ui.confirm = None
                    }))
                    .into_any_element()
            } else {
                button("prefs-paneles", "Restablecer paneles…", this, |w, _| {
                    w.prefs_ui.confirm = Some("paneles")
                })
            }
        }
        "base" => {
            let Some(db) = &w.db else {
                return line("", "Sin base: abriste un archivo suelto.".into(), cx);
            };
            let ws = db.ws.borrow();
            let path = ws.path().map(Path::to_path_buf);
            let backups = ws.backups();
            let shown = path
                .as_ref()
                .map_or("En memoria".into(), |p| p.display().to_string());
            let open = path.clone();
            col()
                .child(line("Ruta:", shown, cx))
                .child(line("Tamaño:", mib(ws.size()), cx))
                .child(
                    row()
                        .children(open.map(|p| {
                            button("prefs-base-carpeta", "Abrir carpeta", this, move |_, cx| {
                                reveal(&p, cx)
                            })
                        }))
                        .child(button(
                            "prefs-base-respaldar",
                            "Respaldar ahora",
                            this,
                            |w, _| w.backup_now(),
                        )),
                )
                .child(line(
                    "Respaldos:",
                    if backups.is_empty() {
                        "ninguno".into()
                    } else {
                        format!("{} junto a la base", backups.len())
                    },
                    cx,
                ))
                .children(
                    backups
                        .into_iter()
                        .take(5)
                        .enumerate()
                        .map(|(i, (p, size))| {
                            let name = p
                                .file_name()
                                .map_or(String::new(), |n| n.to_string_lossy().to_string());
                            row()
                                .text_xs()
                                .child(format!("{name} · {}", mib(size)))
                                .child(button(
                                    format!("prefs-respaldo-{i}"),
                                    "Mostrar",
                                    this,
                                    move |_, cx| reveal(&p, cx),
                                ))
                        }),
                )
                .into_any_element()
        }
        "registro" => {
            let path = crate::app::boot_log::log_path();
            let exists = path.exists();
            col()
                .child(line("Archivo:", path.display().to_string(), cx))
                .child(line(
                    "Estado:",
                    if exists {
                        "con errores registrados"
                    } else {
                        "sin errores registrados"
                    }
                    .into(),
                    cx,
                ))
                .child(button(
                    "prefs-registro-carpeta",
                    "Abrir carpeta",
                    this,
                    move |_, cx| reveal(&path, cx),
                ))
                .into_any_element()
        }
        "acerca" => col()
            .child(line(
                "Versión de la app:",
                env!("CARGO_PKG_VERSION").into(),
                cx,
            ))
            .child(line(
                "Esquema del archivo de proyecto:",
                brew_core::SCHEMA_VERSION.to_string(),
                cx,
            ))
            .child(line(
                "Versión de la base:",
                brew_db::db_version().to_string(),
                cx,
            ))
            .child(line("Interfaz:", "GPUI con Ely GPUI Components".into(), cx))
            .into_any_element(),
        _ => div().into_any_element(),
    }
}
