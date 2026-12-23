//! Barra de iconos a la derecha y el panel que abre: inspector, proceso (etapas paso a paso),
//! secuencia en marcha, alertas, tablero e interbloqueos. Pulsar el icono activo cierra el
//! panel; la barra queda. Debajo, los iconos de las pestañas de análisis y planta.

use brew_core::Plant;
use ely_gpui_component::primitives::IconName;
use gpui::{AnyElement, App, Entity, IntoElement};

use crate::app::PlantWindow;
use crate::app::right::RightView;
use crate::views::rail::{Entry, rail};
use crate::views::side_panel::{
    RIGHT_TABS, entry, focused_tab, open_section, side_from_id, side_id,
};

pub(super) fn icon(v: RightView) -> IconName {
    match v {
        RightView::Inspector => IconName::PanelRight,
        RightView::Process => IconName::ListOrdered,
        RightView::Sequences => IconName::Workflow,
        RightView::Alerts => IconName::Bell,
        RightView::Board => IconName::LayoutDashboard,
        RightView::Interlocks => IconName::Shield,
    }
}

/// Lo que pide atención sin abrir el panel.
fn badge(v: RightView, plant: &Plant) -> usize {
    match v {
        RightView::Inspector | RightView::Board => 0,
        RightView::Process => {
            let (met, total) = plant.stage_progress();
            total - met
        }
        RightView::Sequences => plant.run().is_some_and(|r| !r.status.is_over()) as usize,
        RightView::Alerts => plant.alerts().open().count(),
        // Disparados, enclavados o puenteados: lo que pide atención.
        RightView::Interlocks => plant
            .project
            .interlocks
            .iter()
            .filter(|il| {
                !matches!(
                    plant.interlock_state(il),
                    brew_core::InterlockStatus::Ok | brew_core::InterlockStatus::Pending(_)
                )
            })
            .count(),
    }
}

/// Arriba, los paneles de operar; debajo, las pestañas de analizar y de planta.
pub fn right_bar(
    w: &PlantWindow,
    plant: &Plant,
    this: Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let panels = RightView::ALL
        .into_iter()
        .filter(|v| super::side_panel::shown(plant, v.id()))
        .map(|v| Entry {
            id: v.id(),
            icon: icon(v),
            label: v.label().to_string(),
            badge: badge(v, plant),
        })
        .collect();
    let groups = std::iter::once(panels)
        .chain(RIGHT_TABS.iter().map(|g| {
            g.iter()
                .filter(|s| super::side_panel::shown(plant, side_id(**s)))
                .map(|s| entry(w, plant, *s))
                .collect::<Vec<_>>()
        }))
        .filter(|g| !g.is_empty())
        .collect();
    let selected: Vec<&str> = w
        .show_inspector
        .then(|| w.right.id())
        .into_iter()
        .chain(focused_tab(w).filter(|id| {
            RIGHT_TABS
                .iter()
                .flat_map(|g| g.iter())
                .any(|s| side_id(*s) == *id)
        }))
        .collect();
    rail(
        "actividad-derecha",
        groups,
        Vec::new(),
        &selected,
        true,
        move |id, cx| {
            this.update(cx, |w, cx| {
                if let Some(v) = RightView::from_id(id) {
                    if w.show_inspector && w.right == v {
                        w.show_inspector = false;
                    } else {
                        w.right = v;
                        w.show_inspector = true;
                    }
                } else if let Some(side) = side_from_id(id) {
                    open_section(w, side, cx);
                }
                cx.notify();
            })
        },
        cx,
    )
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
        RightView::Board => super::board(plant, this, cx).into_any_element(),
        RightView::Interlocks => super::interlocks(w, plant, this, cx).into_any_element(),
    }
}
