//! Barra de título del editor (`TitleBar` de Ely, una sola fila con la del sistema): a la
//! izquierda el ícono, paneles, archivo e historial y simulación; el hueco del medio arrastra la
//! ventana; a la derecha usuario, modo, paneles, paro de emergencia y los botones de la ventana.

use brew_core::{Command, Mode, Plant};
use ely_gpui_component::primitives::Tooltip;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    data_display::{Badge, Tone},
    menus::{DropdownMenu, Menu, MenuItem},
    primitives::IconName,
    shell::TitleBar,
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder, px,
};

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
fn user_menu(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    compact: bool,
) -> DropdownMenu {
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
    let label = if compact {
        plant
            .project
            .user(&w.user)
            .map_or(w.user.0.clone(), |u| u.name.clone())
    } else {
        w.user_line()
    };
    DropdownMenu::new("usuario", label, menu)
        .icon(IconName::User)
        .variant(ButtonVariant::Ghost)
}

/// Ancho de ventana, en px lógicos, por debajo del cual la barra se compacta.
const COMPACT: f32 = 1700.0;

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
    // Angosta: sin la insignia de modo ni el rol (van al tooltip) y la velocidad en un menú.
    let compact = w.window_px.0 > 0.0 && w.window_px.0 < COMPACT;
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
    let left = div()
        .flex()
        .items_center()
        .gap_1()
        .child(super::app_icon(16.0))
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
                .flex_shrink(1.0)
                .min_w(px(60.0))
                .truncate()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(plant.project.name.clone()),
        )
        .when(!compact, |bar| {
            bar.child(
                div().flex_none().child(
                    Badge::new(if real {
                        "Modo real: sin hardware, no se opera"
                    } else {
                        "Modo prueba"
                    })
                    .tone(if real { Tone::Warning } else { Tone::Neutral }),
                ),
            )
        })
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
            IconButton::new("configuracion-app", IconName::SlidersHorizontal)
                .tooltip("Configuración de la aplicación (Ctrl+,)")
                .on_click(act(&this, |w| w.open_prefs())),
        )
        .child(
            IconButton::new("primeros-pasos", IconName::ListChecks)
                .tooltip("Primeros pasos del proyecto")
                .on_click(act(&this, |w| {
                    w.steps.hidden = false;
                    w.side = crate::app::Side::Projects;
                    w.show_side = true;
                })),
        )
        .child(crate::views::theme_toggle(cx))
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
        .child(
            div()
                .flex_none()
                .child(sim_controls(w, plant, this.clone(), compact)),
        );
    let right = div()
        .flex()
        .items_center()
        .gap_1()
        .child(div().flex_none().child(user_menu(w, plant, &this, compact)))
        .child(separator(cx))
        .child(
            IconButton::new("modo", IconName::Cpu)
                .variant(ButtonVariant::Ghost)
                .tooltip(if real {
                    format!("Modo real: sin hardware, no se opera. {mode_tip}")
                } else {
                    format!("Modo prueba. {mode_tip}")
                })
                .on_click(act(&this, move |w| {
                    w.run(Command::SetMode { mode: mode_to })
                })),
        )
        .child(stage_chip(w, plant, &this, compact))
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
            "Mostrar u ocultar el panel derecho (inspector, proceso, secuencia y alertas)",
            w.show_inspector,
            |w| w.show_inspector = !w.show_inspector,
        ))
        .child(separator(cx))
        .child(div().flex_none().pr_2().child(estop));
    TitleBar::new("barra-titulo").child(left).action(right)
}

/// Indicador de la etapa actual (antes, la franja de proceso): código, nombre y condiciones
/// cumplidas; el clic abre la vista «Proceso» del panel derecho, o la cierra si ya está.
fn stage_chip(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    compact: bool,
) -> impl IntoElement {
    use crate::app::right::RightView;
    let (met, total) = plant.stage_progress();
    let label = if compact {
        plant.project.stage_code(plant.stage)
    } else if total == 0 {
        plant.project.stage_text(plant.stage)
    } else {
        format!("{} · {met}/{total}", plant.project.stage_text(plant.stage))
    };
    let open = w.show_inspector && w.right == RightView::Process;
    div()
        .id("etapa-actual")
        .flex_none()
        .tooltip(Tooltip::text(format!(
            "{} · clic: etapas paso a paso",
            super::stage_summary(plant)
        )))
        .child(
            Button::new("etapa-chip", label)
                .icon(IconName::ListOrdered)
                .variant(if open {
                    ButtonVariant::Subtle
                } else {
                    ButtonVariant::Ghost
                })
                .on_click(act(this, move |w| {
                    if open {
                        w.show_inspector = false;
                    } else {
                        w.right = RightView::Process;
                        w.show_inspector = true;
                    }
                })),
        )
}
