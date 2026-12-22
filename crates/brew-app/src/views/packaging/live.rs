//! Lo que pasa en la línea: tarjetas con lo producido y cada máquina con su estado, su paro,
//! sus piezas y el transportador que la sigue.

use brew_core::Plant;
use brew_core::manufacturing::Oee;
use ely_gpui_component::{data_display::Badge, motion::ProgressBar, theme::ActiveTheme};
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};

use crate::theme::state_tone;
use crate::views::format;
use crate::views::statistics::tile;

pub(super) fn tiles(plant: &Plant, cx: &App) -> AnyElement {
    let k = &plant.project.packaging;
    let r = plant.packaging();
    let oee = r.oee(k.bottleneck_per_s(), plant.sim_time_s);
    let cost = plant
        .project
        .open_batch()
        .or(plant.project.batches.last())
        .and_then(|b| brew_core::cost::batch_cost(plant, &b.id));
    let (per_bottle, per_case) = cost.as_ref().map_or(("—".into(), "—".into()), |c| {
        let m = |v: Option<f64>| v.map_or("—".to_string(), |x| c.currency.format(x));
        (m(c.per_bottle()), m(c.per_case()))
    });
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .child(tile(
            "env-t-estado",
            "Línea",
            r.state.label().into(),
            format!("{} de {} botellas entraron", r.started, r.planned),
            "Envasando, detenida o terminada; el plan sale de los litros del lote.",
            cx,
        ))
        .child(tile(
            "env-t-botellas",
            "Botellas buenas",
            r.bottles.to_string(),
            format!("{} cajas · {} tarimas", r.cases, r.pallets),
            "Botellas que salieron de la última máquina de botellas; las que no completan una \
             caja quedan sueltas en el lote de producto terminado.",
            cx,
        ))
        .child(tile(
            "env-t-merma",
            "Rechazo y merma",
            r.rejected.to_string(),
            format!("{} L de cerveza", format::number(r.scrap_l)),
            "Botellas con llenado bajo o rechazadas en inspección u otra máquina; la cerveza que \
             llevaban es merma.",
            cx,
        ))
        .child(tile(
            "env-t-oee",
            "OEE de la línea",
            format::percent(100.0 * oee),
            format!(
                "cuello de botella {} bpm",
                format::number(60.0 * k.bottleneck_per_s())
            ),
            "Botellas buenas contra lo que daría la máquina más lenta en el tiempo de la corrida.",
            cx,
        ))
        .child(tile(
            "env-t-costo",
            "Costo por botella",
            per_bottle,
            format!("{per_case} por caja"),
            "Costo del lote (materiales, energía, mano de obra, mantenimiento…) entre sus \
             botellas buenas.",
            cx,
        ))
        .into_any_element()
}

pub(super) fn machines(plant: &Plant, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let k = &p.packaging;
    if k.is_empty() {
        return div()
            .text_sm()
            .text_color(colors.fg_muted)
            .child("El proyecto no tiene línea: agrega máquinas en la configuración.")
            .into_any_element();
    }
    let r = plant.packaging();
    let n = k.stations.len();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .children(k.stations.iter().enumerate().map(|(i, s)| {
            let e = p.equipment(&s.equipment_id);
            let tag = e.map_or(s.equipment_id.0.clone(), |e| e.tag.clone());
            let st = r.stations.get(i).cloned().unwrap_or_default();
            let m = plant.manufacturing().machine(&s.equipment_id);
            let oee = m.map_or(f64::NAN, |m| {
                Oee::of(m, p.ideal_cycle_s(&s.equipment_id)).oee()
            });
            let mut card = div()
                .flex()
                .flex_col()
                .gap_1()
                .p_2()
                .w(px(150.0))
                .rounded_md()
                .border_1()
                .border_color(colors.border)
                .bg(colors.surface)
                .child(div().text_sm().child(tag))
                .child(
                    div()
                        .text_xs()
                        .text_color(colors.fg_muted)
                        .child(s.role.label()),
                );
            if let Some(e) = e {
                card = card.child(Badge::new(e.state.label()).tone(state_tone(e.state)).dot());
            }
            card = card
                .child(div().text_xs().child(match st.down {
                    Some(c) => format!("Paro: {}", c.label()),
                    None if st.setup_left_s > 0.0 => "Cambio de formato".into(),
                    None => format!("{} /min", format::number(s.rate_per_min)),
                }))
                .child(
                    div()
                        .text_xs()
                        .child(format!("{} hechas · {} buenas", st.made, st.good)),
                )
                .child(
                    div()
                        .text_xs()
                        .child(format!("OEE {}", format::percent(100.0 * oee))),
                );
            let conveyor = (i + 1 < n).then(|| {
                let fill = if s.buffer > 0 {
                    f64::from(st.buffer) / f64::from(s.buffer)
                } else {
                    0.0
                };
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .w(px(70.0))
                    .child(div().text_xs().child(format!("{}/{}", st.buffer, s.buffer)))
                    .child(ProgressBar::new(format!("env-banda-{i}"), fill as f32))
            });
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(card)
                .children(conveyor)
        }))
        .into_any_element()
}
