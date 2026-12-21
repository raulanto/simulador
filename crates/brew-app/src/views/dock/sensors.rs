//! Vista «Sensores»: todos los sensores con su equipo, lectura, umbral cruzado y un botón para
//! graficarlo; debajo, la gráfica en vivo del elegido.

use brew_core::{Plant, Severity};
use ely_gpui_component::{
    buttons::{ButtonVariant, IconButton},
    data_display::Badge,
    primitives::IconName,
    theme::ActiveTheme,
};
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};

use crate::app::PlantWindow;
use crate::theme::severity_tone;
use crate::views::trend::trend;
use crate::views::{act, readout};

pub fn sensors(
    w: &PlantWindow,
    plant: &Plant,
    tab: u32,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let muted = cx.theme().colors.fg_muted;
    let rows = plant.project.sensors.iter().map(|s| {
        let owner = plant
            .project
            .equipment(&s.equipment_id)
            .map_or("—".to_string(), |e| e.tag.clone());
        let crossed = plant.readings().get(&s.id).and_then(|v| s.worst_alarm(*v));
        let status = plant.diagnosis(&s.id).status;
        let mark = match crossed {
            _ if status != brew_core::Ne107::Ok => Badge::new(format!("NE 107 {}", status.code()))
                .tone(severity_tone(status.severity())),
            Some(a) => Badge::new(format!("{} · {}", a.limit.code(), a.severity().label()))
                .tone(severity_tone(a.severity())),
            None => Badge::new("Normal").tone(severity_tone(Severity::Info)),
        };
        let id = s.id.clone();
        let view = s.id.clone();
        let on = w.chart.as_ref() == Some(&s.id);
        div()
            .flex()
            .items_center()
            .gap_3()
            .text_sm()
            .child(
                div()
                    .w_24()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(s.tag.clone()),
            )
            .child(div().w_20().text_color(muted).child(owner))
            .child(div().w_24().child(readout::reading(plant, s)))
            .child(div().flex_1().child(mark.dot()))
            .child(
                IconButton::new(format!("ver-{tab}-{}", s.id), IconName::Eye)
                    .tooltip(format!("Ver el estado de {} en su pestaña", s.tag))
                    .variant(ButtonVariant::Ghost)
                    .on_click(crate::views::act_cx(this, move |w, cx| {
                        w.open_sensor(view.clone(), cx)
                    })),
            )
            .child(
                IconButton::new(format!("graficar-{tab}-{}", s.id), IconName::ChartLine)
                    .tooltip(format!("Graficar {} en vivo", s.tag))
                    .variant(if on {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .on_click(act(this, move |w| w.show_trend(id.clone()))),
            )
    });
    let charted = w.chart.as_ref().and_then(|id| plant.project.sensor(id));
    div()
        .id(("sensores", tab as usize))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .children(rows)
                .children(charted.map(|s| trend(w, plant, s, cx))),
        )
}
