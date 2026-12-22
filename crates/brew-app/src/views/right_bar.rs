//! Barra de iconos a la derecha y el panel que abre: inspector, proceso (etapas paso a paso),
//! secuencia en marcha y alertas. Pulsar el icono activo cierra el panel; la barra queda.

use brew_core::Plant;
use ely_gpui_component::primitives::IconName;
use ely_gpui_component::shell::{ActivityBar, ActivityItem};
use gpui::{AnyElement, App, Entity, IntoElement};

use crate::app::PlantWindow;
use crate::app::right::RightView;

fn icon(v: RightView) -> IconName {
    match v {
        RightView::Inspector => IconName::PanelRight,
        RightView::Process => IconName::ListOrdered,
        RightView::Sequences => IconName::Workflow,
        RightView::Alerts => IconName::Bell,
    }
}

/// Lo que pide atención sin abrir el panel.
fn badge(v: RightView, plant: &Plant) -> usize {
    match v {
        RightView::Inspector => 0,
        RightView::Process => {
            let (met, total) = plant.stage_progress();
            total - met
        }
        RightView::Sequences => plant.run().is_some_and(|r| !r.status.is_over()) as usize,
        RightView::Alerts => plant.alerts().open().count(),
    }
}

pub fn right_bar(w: &PlantWindow, plant: &Plant, this: Entity<PlantWindow>) -> impl IntoElement {
    let bar = RightView::ALL
        .into_iter()
        .fold(ActivityBar::new("actividad-derecha"), |bar, v| {
            let item = ActivityItem::new(v.id(), icon(v), v.label());
            bar.item(match badge(v, plant) {
                0 => item,
                n => item.badge(n as u32),
            })
        });
    let bar = if w.show_inspector {
        bar.selected(w.right.id())
    } else {
        bar
    };
    bar.on_select(move |id, _, cx| {
        let Some(v) = RightView::from_id(id.as_ref()) else {
            return;
        };
        this.update(cx, |w, cx| {
            if w.show_inspector && w.right == v {
                w.show_inspector = false;
            } else {
                w.right = v;
                w.show_inspector = true;
            }
            cx.notify();
        })
    })
}

pub fn right_panel(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    match w.right {
        RightView::Inspector => super::inspector(w, plant, this, cx).into_any_element(),
        RightView::Process => super::process::process(w, plant, this, cx).into_any_element(),
        RightView::Sequences => super::sequences::sequences(w, plant, this, cx).into_any_element(),
        RightView::Alerts => super::alerts(plant, this, cx).into_any_element(),
    }
}
