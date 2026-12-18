//! Controles que flotan sobre el diagrama: zoom con encaje, minimapa y el aviso de candado.

use ely_gpui_component::{
    canvas::{MiniMap, ZoomControls},
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use super::layout::Node;
use crate::app::sequence_window::SequenceWindow;

pub fn floating(
    w: &SequenceWindow,
    nodes: &[Node],
    locked: bool,
    this: Entity<SequenceWindow>,
    cx: &App,
) -> Vec<AnyElement> {
    let colors = &cx.theme().colors;
    let float = || {
        div()
            .absolute()
            .flex()
            .items_center()
            .gap_1()
            .p_1()
            .rounded_md()
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface)
            .shadow_md()
    };
    let (zoom_to, fit_to, on_map) = (this.clone(), this.clone(), this);
    let size = w.canvas_size.get();
    let mut out = vec![
        float()
            .bottom(px(12.0))
            .right(px(12.0))
            .child(
                ZoomControls::new("zoom-flujo", w.viewport.zoom)
                    .on_zoom(move |z, _, cx| {
                        zoom_to.update(cx, |w, cx| {
                            w.viewport = w
                                .viewport
                                .zoomed(z / w.viewport.zoom, (size.0 / 2.0, size.1 / 2.0));
                            cx.notify();
                        })
                    })
                    .on_fit(move |_, cx| {
                        fit_to.update(cx, |w, cx| {
                            w.fit();
                            cx.notify();
                        })
                    }),
            )
            .into_any_element(),
    ];
    if w.show_map {
        let frames: Vec<_> = nodes.iter().map(|n| n.frame).collect();
        out.push(
            float()
                .bottom(px(12.0))
                .left(px(12.0))
                .child(
                    MiniMap::new("minimapa-flujo", frames, w.viewport, size).on_viewport(
                        move |v, _, cx| {
                            on_map.update(cx, |w, cx| {
                                w.viewport = v;
                                cx.notify();
                            })
                        },
                    ),
                )
                .into_any_element(),
        );
    }
    if locked {
        out.push(
            float()
                .top(px(12.0))
                .left(px(12.0))
                .px_2()
                .text_sm()
                .child(ely_gpui_component::primitives::Icon::new(IconName::Lock))
                .child("En marcha: el diagrama no se puede editar hasta que termine o se aborte.")
                .into_any_element(),
        );
    }
    out
}
