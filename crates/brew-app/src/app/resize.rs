//! Paneles con asa para cambiar su tamaño: el `resize_handle` de Ely y un arrastre propio que
//! guarda el ancho o el alto en px, dentro de un mínimo y un máximo.

use std::cell::Cell;

use ely_gpui_component::layout::resize_handle;
use gpui::{
    App, AppContext, Axis, DragMoveEvent, EmptyView, Entity, IntoElement, Pixels,
    StatefulInteractiveElement, px,
};

use super::PlantWindow;

/// Qué panel se redimensiona.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Side,
    Inspector,
    Bottom,
    /// Alto de la lista en las pestañas de Materiales y Lotes (el detalle va debajo).
    List,
}

impl Panel {
    /// Mínimo y máximo en px.
    fn limits(self) -> (f32, f32) {
        match self {
            Panel::Side => (240.0, 640.0),
            Panel::Inspector => (260.0, 720.0),
            Panel::Bottom => (120.0, 560.0),
            Panel::List => (160.0, 1200.0),
        }
    }
}

/// Medidas de los paneles mientras la app está abierta.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanelSizes {
    pub side: f32,
    pub inspector: f32,
    pub bottom: f32,
    pub list: f32,
}

impl Default for PanelSizes {
    fn default() -> Self {
        Self {
            side: 380.0,
            inspector: 360.0,
            bottom: 210.0,
            list: 420.0,
        }
    }
}

impl PanelSizes {
    fn slot(&mut self, panel: Panel) -> &mut f32 {
        match panel {
            Panel::Side => &mut self.side,
            Panel::Inspector => &mut self.inspector,
            Panel::Bottom => &mut self.bottom,
            Panel::List => &mut self.list,
        }
    }

    /// Nueva medida al mover el puntero `moved` px desde que empezó el arrastre.
    fn resized(panel: Panel, start: f32, moved: f32) -> f32 {
        // El inspector y la consola crecen al arrastrar hacia la izquierda o hacia arriba.
        let delta = match panel {
            Panel::Side | Panel::List => moved,
            Panel::Inspector | Panel::Bottom => -moved,
        };
        let (min, max) = panel.limits();
        (start + delta).clamp(min, max)
    }
}

/// Lo que viaja con el arrastre del asa.
pub struct PanelDrag {
    panel: Panel,
    start: f32,
    anchor: Cell<Option<Pixels>>,
}

/// Asa entre un panel y el plano.
pub fn handle(panel: Panel, w: &PlantWindow, cx: &App) -> impl IntoElement {
    let (id, axis) = match panel {
        Panel::Side => ("asa-izquierda", Axis::Horizontal),
        Panel::Inspector => ("asa-inspector", Axis::Horizontal),
        Panel::Bottom => ("asa-consola", Axis::Vertical),
        Panel::List => ("asa-lista", Axis::Vertical),
    };
    let start = *w.panels.clone().slot(panel);
    resize_handle(id, axis, cx).on_drag(
        PanelDrag {
            panel,
            start,
            anchor: Cell::new(None),
        },
        |_, _, _, cx| cx.new(|_| EmptyView),
    )
}

/// Se engancha a la raíz de la ventana: mueve el panel que se esté arrastrando.
pub fn on_drag_move(
    this: Entity<PlantWindow>,
) -> impl Fn(&DragMoveEvent<PanelDrag>, &mut gpui::Window, &mut App) {
    move |event, _, cx| {
        let drag = event.drag(cx);
        let along = match drag.panel {
            Panel::Bottom | Panel::List => event.event.position.y,
            _ => event.event.position.x,
        };
        let anchor = drag.anchor.get().unwrap_or_else(|| {
            drag.anchor.set(Some(along));
            along
        });
        let (panel, size) = (
            drag.panel,
            PanelSizes::resized(drag.panel, drag.start, f32::from(along - anchor)),
        );
        this.update(cx, |w, cx| {
            *w.panels.slot(panel) = size;
            cx.notify();
        });
    }
}

/// La medida guardada, sin pasar de una parte de la ventana: en una ventana angosta los paneles
/// ceden para que el plano siga a la vista. La medida del usuario se conserva al agrandar.
fn fitted(saved: f32, panel: Panel, window: (f32, f32)) -> f32 {
    let (share, floor) = match panel {
        Panel::Side => (window.0 * 0.27, 220.0),
        Panel::Inspector => (window.0 * 0.27, 240.0),
        Panel::Bottom => (window.1 * 0.38, 110.0),
        Panel::List => return saved,
    };
    if share <= 0.0 {
        return saved;
    }
    saved.min(share.max(floor))
}

/// Px como `gpui::Pixels`.
pub fn size(w: &PlantWindow, panel: Panel) -> Pixels {
    px(fitted(*w.panels.clone().slot(panel), panel, w.window_px))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resizing_follows_the_pointer_and_respects_limits() {
        assert_eq!(PanelSizes::resized(Panel::Side, 320.0, 50.0), 370.0);
        assert_eq!(PanelSizes::resized(Panel::Inspector, 360.0, 40.0), 320.0);
        assert_eq!(PanelSizes::resized(Panel::Bottom, 210.0, -100.0), 310.0);
        assert_eq!(PanelSizes::resized(Panel::Side, 320.0, -900.0), 240.0);
        assert_eq!(PanelSizes::resized(Panel::List, 420.0, 80.0), 500.0);
        assert_eq!(PanelSizes::resized(Panel::Inspector, 360.0, -900.0), 720.0);
        // En 1280 x 720 el inspector de 360 cabe; en 853 de ancho cede, sin bajar de 240.
        assert!((fitted(360.0, Panel::Inspector, (1280.0, 720.0)) - 345.6).abs() < 1e-3);
        assert_eq!(fitted(360.0, Panel::Inspector, (853.0, 720.0)), 240.0);
        assert_eq!(fitted(210.0, Panel::Bottom, (0.0, 0.0)), 210.0);
    }
}
