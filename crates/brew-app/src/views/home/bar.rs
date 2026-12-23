//! Barra discreta del inicio, que también es la barra de título: transparente sobre las medusas,
//! con el ícono y el nombre en tenue a la izquierda y, a la derecha, tema, abrir, importar y los
//! botones de la ventana. Sus huecos arrastran la ventana y el doble clic la maximiza.

use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    primitives::IconName,
    shell::{WindowControls, drag_region},
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled, Window, div,
    px,
};

use crate::app::PlantWindow;
use crate::views::act_cx;

#[derive(IntoElement)]
pub struct HomeBar {
    pub this: Entity<PlantWindow>,
}

impl RenderOnce for HomeBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let this = self.this;
        let muted = cx.theme().colors.fg_muted;
        drag_region("inicio-barra", window, cx)
            .relative()
            .w_full()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .h(px(36.0))
            .pl_3()
            .child(crate::views::app_icon(16.0))
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child("Simulador de planta"),
            )
            .child(div().flex_1())
            .child(
                // Los botones no arrastran: tapan la zona de arrastre debajo.
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .occlude()
                    .child(crate::views::theme_toggle(cx))
                    .child(
                        IconButton::new("inicio-configuracion-app", IconName::SlidersHorizontal)
                            .variant(ButtonVariant::Ghost)
                            .tooltip("Configuración de la aplicación (Ctrl+,)")
                            .on_click(act_cx(&this, |w, _| w.open_prefs())),
                    )
                    .child(
                        IconButton::new("inicio-abrir", IconName::FolderOpen)
                            .variant(ButtonVariant::Ghost)
                            .tooltip("Abrir .brew.json")
                            .on_click(act_cx(&this, |w, cx| w.import_project(true, false, cx))),
                    )
                    .child(
                        IconButton::new("inicio-importar", IconName::Upload)
                            .variant(ButtonVariant::Ghost)
                            .tooltip("Importar a la lista")
                            .on_click(act_cx(&this, |w, cx| w.import_project(false, false, cx))),
                    )
                    .child(
                        IconButton::new("inicio-importar-paquete", IconName::Folder)
                            .variant(ButtonVariant::Ghost)
                            .tooltip("Importar .brewproj (carpeta) a la lista")
                            .on_click(act_cx(&this, |w, cx| w.import_project(false, true, cx))),
                    )
                    .child(WindowControls::new("inicio-ventana")),
            )
    }
}
