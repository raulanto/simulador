//! Tabla por material, diente de sierra y órdenes de compra.

use brew_core::{ElementId, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    charts::{LineChart, Series},
    data_display::{Badge, Tone},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use crate::app::PlantWindow;
use crate::views::format;

/// Materiales que se siguen: con política o con demanda de clientes.
fn watched(plant: &Plant) -> Vec<&brew_core::materials::Material> {
    let s = &plant.project.supply;
    plant
        .project
        .inventory
        .materials
        .iter()
        .filter(|m| s.policy(&m.id).is_some() || s.demand.iter().any(|d| d.material_id == m.id))
        .collect()
}

fn cell(text: impl Into<String>, w: f32) -> gpui::Div {
    div().w(px(w)).flex_none().text_sm().child(text.into())
}

pub(super) fn materials(
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let s = &p.supply;
    let list = watched(plant);
    if list.is_empty() {
        return div()
            .text_sm()
            .text_color(colors.fg_muted)
            .child("Ningún material tiene política ni demanda: agrégalas en la configuración.")
            .into_any_element();
    }
    let head = div()
        .flex()
        .gap_2()
        .pb_1()
        .border_b_1()
        .border_color(colors.border)
        .text_color(colors.fg_muted)
        .children(
            [
                ("Material", 200.0),
                ("Disponible", 100.0),
                ("Posición", 100.0),
                ("Reorden (s)", 100.0),
                ("Cobertura", 90.0),
                ("Fill rate", 80.0),
                ("Estado", 130.0),
            ]
            .map(|(t, w)| cell(t, w)),
        );
    let rows = list.into_iter().map(|m| {
        let u = m.unit.symbol();
        let level = p.inventory.available_of(&m.id);
        let position = plant.inventory_position(&m.id);
        let policy = s.policy(&m.id);
        let reorder = policy.map(|pol| s.reorder_point(pol));
        let run = plant.supply().material(&m.id).cloned().unwrap_or_default();
        let cover = policy
            .filter(|pol| pol.demand_per_day > 0.0)
            .map_or("—".to_string(), |pol| {
                format!("{} d", format::number(level / pol.demand_per_day))
            });
        let on_order = plant.supply().on_order(&m.id) > 0.0;
        let (state, tone) = if level <= 1e-9 {
            ("Agotado", Tone::Danger)
        } else if reorder.is_some_and(|r| position <= r) {
            ("Bajo el reorden", Tone::Warning)
        } else if on_order {
            ("En camino", Tone::Info)
        } else {
            ("Bien", Tone::Success)
        };
        let order = {
            let this = this.clone();
            let id: ElementId = m.id.clone();
            Button::new(format!("inv-pedir-{}", m.id.0), "Pedir")
                .variant(ButtonVariant::Ghost)
                .disabled(!can || policy.is_none())
                .on_click(move |_, _, cx| {
                    let id = id.clone();
                    this.update(cx, |w, cx| {
                        w.supply_order(id);
                        cx.notify();
                    })
                })
        };
        div()
            .flex()
            .items_center()
            .gap_2()
            .py_1()
            .border_b_1()
            .border_color(colors.border)
            .child(cell(m.name.clone(), 200.0))
            .child(cell(format::value(level, u), 100.0))
            .child(cell(format::value(position, u), 100.0))
            .child(cell(
                reorder.map_or("—".into(), |r| format::value(r, u)),
                100.0,
            ))
            .child(cell(cover, 90.0))
            .child(cell(format::percent(100.0 * run.fill_rate()), 80.0))
            .child(div().w(px(130.0)).child(Badge::new(state).tone(tone).dot()))
            .child(order)
    });
    div()
        .flex()
        .flex_col()
        .child(head)
        .children(rows)
        .into_any_element()
}

/// Puntos de la gráfica: el nivel en escalones, remuestreado a `n` instantes.
fn steps(trace: &[(f64, f64)], until: f64, n: usize) -> Vec<(f64, f64)> {
    let Some(&(from, _)) = trace.first() else {
        return Vec::new();
    };
    let span = (until - from).max(1.0);
    let mut k = 0;
    (0..n)
        .map(|i| {
            let t = from + span * i as f64 / (n - 1).max(1) as f64;
            while k + 1 < trace.len() && trace[k + 1].0 <= t {
                k += 1;
            }
            (t, trace[k].1)
        })
        .collect()
}

pub(super) fn saw_tooth(plant: &Plant, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let s = &plant.project.supply;
    let charts: Vec<AnyElement> = s
        .policies
        .iter()
        .filter_map(|pol| {
            let m = plant.project.inventory.material(&pol.material_id)?;
            let trace = &plant.supply().material(&m.id)?.trace;
            let pts = steps(trace, plant.sim_time_s, 120);
            if pts.len() < 2 {
                return None;
            }
            let labels: Vec<String> = pts.iter().map(|(t, _)| format::clock(*t)).collect();
            let reorder = s.reorder_point(pol);
            let chart = LineChart::new(format!("inv-sierra-{}", m.id.0), labels)
                .series(Series::new(m.name.clone(), pts.iter().map(|(_, l)| *l)))
                .rule(
                    reorder,
                    format!("Reorden: {}", format::value(reorder, m.unit.symbol())),
                )
                .format(format::number);
            Some(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_sm().child(m.name.clone()))
                    .child(div().h(px(200.0)).child(chart))
                    .into_any_element(),
            )
        })
        .collect();
    if charts.is_empty() {
        return div()
            .text_sm()
            .text_color(colors.fg_muted)
            .child("Corre la simulación para ver el nivel de los materiales con política.")
            .into_any_element();
    }
    div()
        .flex()
        .flex_col()
        .gap_3()
        .children(charts)
        .into_any_element()
}

pub(super) fn orders(plant: &Plant, cx: &App) -> AnyElement {
    let colors = &cx.theme().colors;
    let p = &plant.project;
    let orders = &plant.supply().orders;
    if orders.is_empty() {
        return div()
            .text_sm()
            .text_color(colors.fg_muted)
            .child("Todavía no hay órdenes de compra en esta corrida.")
            .into_any_element();
    }
    // Las abiertas primero, luego las más recientes.
    let mut list: Vec<_> = orders.iter().collect();
    list.sort_by(|a, b| {
        let open = |o: &brew_core::supply::Order| o.lot.is_none() && o.refused.is_none();
        open(b)
            .cmp(&open(a))
            .then(b.placed_s.total_cmp(&a.placed_s))
    });
    div()
        .flex()
        .flex_col()
        .children(list.into_iter().take(50).map(|o| {
            let m = p.inventory.material(&o.material_id);
            let name = m.map_or(o.material_id.0.clone(), |m| m.name.clone());
            let u = m.map_or("", |m| m.unit.symbol());
            let supplier = p
                .inventory
                .supplier(&o.supplier_id)
                .map_or(o.supplier_id.0.clone(), |s| s.name.clone());
            let (state, tone) = match (&o.lot, &o.refused) {
                (Some(l), _) => (format!("Recibida: {l}"), Tone::Success),
                (_, Some(why)) => (format!("Rechazada: {why}"), Tone::Danger),
                _ => (
                    format!(
                        "En camino, llega en {}",
                        format::duration((o.due_s - plant.sim_time_s).max(0.0))
                    ),
                    Tone::Info,
                ),
            };
            div()
                .flex()
                .items_center()
                .gap_2()
                .py_1()
                .border_b_1()
                .border_color(colors.border)
                .child(cell(o.id.clone(), 80.0))
                .child(cell(name, 200.0))
                .child(cell(format::value(o.quantity, u), 100.0))
                .child(cell(supplier, 180.0))
                .child(cell(format!("pedida {}", format::clock(o.placed_s)), 140.0))
                .child(Badge::new(state).tone(tone))
        }))
        .into_any_element()
}
