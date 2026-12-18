//! Barra superior en grupos: paneles, archivo e historial, simulación, modo y paro de emergencia.

use brew_core::{Command, Mode, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    data_display::{Badge, Tone},
    menus::{DropdownMenu, Menu, MenuItem},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use super::{act, sim_controls};
use crate::app::PlantWindow;

/// Botón de icono que muestra u oculta un panel; resaltado si está visible.
fn panel_toggle(
    this: &Entity<PlantWindow>,
    key: &'static str,
    icon: IconName,
    tip: &'static str,
    on: bool,
    flip: fn(&mut PlantWindow),
) -> IconButton {
    IconButton::new(key, icon)
        .variant(if on {
            ButtonVariant::Subtle
        } else {
            ButtonVariant::Ghost
        })
        .tooltip(tip)
        .on_click(act(this, flip))
}

/// Usuario activo: quien firma las órdenes. Sin contraseña; los permisos los decide el dominio.
fn user_menu(w: &PlantWindow, plant: &Plant, this: &Entity<PlantWindow>) -> DropdownMenu {
    let menu = plant.project.users.iter().fold(Menu::new(), |m, u| {
        let role = plant
            .project
            .role(&u.role)
            .map_or("sin rol", |r| r.name.as_str());
        let (this, id) = (this.clone(), u.id.clone());
        m.item(
            MenuItem::new(format!("{} · {role}", u.name))
                .icon(IconName::User)
                .on_click(move |_, cx| {
                    this.update(cx, |w, cx| {
                        w.user = id.clone();
                        cx.notify();
                    })
                }),
        )
    });
    DropdownMenu::new("usuario", w.user_line(), menu)
        .icon(IconName::User)
        .variant(ButtonVariant::Ghost)
}

fn separator(cx: &App) -> impl IntoElement {
    div().w_px().h_5().mx_1().bg(cx.theme().colors.border)
}

pub fn toolbar(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let history = plant.history();
    let real = plant.project.mode == Mode::Real;
    let (mode_to, mode_tip) = match plant.project.mode {
        Mode::Test => (Mode::Real, "Pasar a modo real (sin hardware)"),
        Mode::Real => (Mode::Test, "Volver a modo prueba"),
    };
    let estop = if plant.emergency() {
        Button::new("paro", "Restablecer paro")
            .variant(ButtonVariant::Outline)
            .on_click(act(&this, |w| w.run(Command::ResetEmergency)))
    } else {
        Button::new("paro", "PARO DE EMERGENCIA")
            .variant(ButtonVariant::Danger)
            .on_click(act(&this, |w| w.run(Command::EmergencyStop)))
    };
    div()
        .flex()
        .items_center()
        .gap_1()
        .px_2()
        .py_1()
        .child(panel_toggle(
            &this,
            "panel-izq",
            IconName::PanelLeft,
            "Mostrar u ocultar el tablero, las secuencias y el catálogo",
            w.show_side,
            |w| w.show_side = !w.show_side,
        ))
        .child(
            div()
                .px_2()
                .min_w_0()
                .truncate()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(plant.project.name.clone()),
        )
        .child(
            Badge::new(if real {
                "Modo real: sin hardware, no se opera"
            } else {
                "Modo prueba"
            })
            .tone(if real { Tone::Warning } else { Tone::Neutral }),
        )
        .child(separator(cx))
        .children(w.db.is_some().then(|| {
            IconButton::new("inicio", IconName::House)
                .tooltip("Volver al inicio")
                .on_click(act(&this, |w| w.go_home()))
        }))
        .child(
            IconButton::new("configuracion", IconName::Settings)
                .tooltip("Configuración del proyecto")
                .on_click(act(&this, |w| w.open_settings())),
        )
        .child(
            IconButton::new("guardar", IconName::Save)
                .tooltip("Guardar")
                .on_click(act(&this, |w| w.save())),
        )
        .child(
            IconButton::new("deshacer", IconName::Undo2)
                .tooltip("Deshacer")
                .disabled(!history.can_undo())
                .on_click(act(&this, |w| w.run(Command::Undo))),
        )
        .child(
            IconButton::new("rehacer", IconName::Redo2)
                .tooltip("Rehacer")
                .disabled(!history.can_redo())
                .on_click(act(&this, |w| w.run(Command::Redo))),
        )
        .child(
            IconButton::new("editor-secuencias", IconName::Workflow)
                .tooltip("Abrir editor de secuencias")
                .on_click(super::act_cx(&this, |w, cx| {
                    w.open_sequence_editor(None, cx)
                })),
        )
        .child(separator(cx))
        .child(sim_controls(w, plant, this.clone()))
        .child(div().flex_1())
        .child(user_menu(w, plant, &this))
        .child(separator(cx))
        .child(
            IconButton::new("modo", IconName::Cpu)
                .variant(ButtonVariant::Ghost)
                .tooltip(mode_tip)
                .on_click(act(&this, move |w| {
                    w.run(Command::SetMode { mode: mode_to })
                })),
        )
        .child(panel_toggle(
            &this,
            "panel-abajo",
            IconName::PanelBottom,
            "Mostrar u ocultar alertas y bitácora",
            w.show_bottom,
            |w| w.show_bottom = !w.show_bottom,
        ))
        .child(panel_toggle(
            &this,
            "panel-der",
            IconName::PanelRight,
            "Mostrar u ocultar el inspector",
            w.show_inspector,
            |w| w.show_inspector = !w.show_inspector,
        ))
        .child(separator(cx))
        .child(estop)
}
