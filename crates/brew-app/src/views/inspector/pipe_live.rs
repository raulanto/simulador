//! Secciones de datos de una tubería: Recorrido (largo, desnivel, codos y accesorios), Hidráulica
//! en vivo (caudal, velocidad, Reynolds, caída de presión, volumen, tránsito y NPSH de la bomba)
//! y Térmica (aislamiento, traceado y temperatura de lo que retiene la línea).

use brew_core::piping::{Fitting, route};
use brew_core::{Connection, EquipmentKind, Permission, Plant};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant, IconButton},
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::muted;
use crate::app::PlantWindow;
use crate::views::act;

fn rows(lines: Vec<String>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .text_sm()
        .children(lines.into_iter().map(|l| div().child(l)))
        .into_any_element()
}

pub fn route(
    w: &PlantWindow,
    c: &Connection,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let can = plant.can(&w.user, Permission::EditPlan) && c.spec.is_some();
    let p = &plant.project;
    let Some(r) = route::info(p, c) else {
        return muted("Falta uno de los extremos.", cx).into_any_element();
    };
    let spec = c.spec.as_ref();
    let mut lines = vec![
        format!("Largo en planta: {:.0} mm", r.plan_mm),
        format!("Desnivel: {:+.0} mm", r.rise_mm),
        format!("Largo real: {:.0} mm", r.length_mm),
        format!(
            "Codos del recorrido: {} de 90° y {} de 45°",
            r.elbows_90, r.elbows_45
        ),
        format!("Quiebres: {}", spec.map_or(0, |s| s.waypoints.len())),
        format!("Pendiente: {} %", spec.map_or(0.0, |s| s.slope_pct)),
    ];
    if let Some(s) = spec {
        lines.extend(
            s.fittings
                .iter()
                .map(|f| format!("{} × {} (K {})", f.count, f.fitting.label(), f.fitting.k())),
        );
    }
    if let Some(d) = p.line_data(c) {
        lines.push(format!(
            "ΣK con codos: {:.2} (codo de 90° K {})",
            d.line.k_sum,
            Fitting::Elbow90.k()
        ));
        lines.push(format!("Volumen retenido: {:.2} L", d.volume_l));
    }
    let knots = spec.map_or(vec![], |s| s.waypoints.clone());
    let knot_rows = knots.iter().enumerate().map(|(i, k)| {
        let id = c.id.clone();
        div()
            .flex()
            .items_center()
            .gap_2()
            .text_sm()
            .child(div().flex_1().child(format!(
                "Quiebre {}: x {:.0}, y {:.0} mm",
                i + 1,
                k.x,
                k.y
            )))
            .child(
                IconButton::new(("quitar-quiebre", i), IconName::Trash2)
                    .tooltip("Quitar el quiebre")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act(this, move |w| w.remove_waypoint(id.clone(), i))),
            )
    });
    let (add, flat, around) = (c.id.clone(), c.id.clone(), c.id.clone());
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(rows(lines))
        .children(knot_rows)
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(
                    Button::new("agregar-quiebre", "Agregar quiebre")
                        .variant(ButtonVariant::Outline)
                        .disabled(!can)
                        .on_click(act(this, move |w| w.add_waypoint(add.clone()))),
                )
                .child(
                    Button::new("volver-codo", "Volver al codo")
                        .variant(ButtonVariant::Ghost)
                        .disabled(!can || knots.is_empty())
                        .on_click(act(this, move |w| w.straighten(flat.clone()))),
                )
                .child(
                    Button::new("reenrutar", "Reenrutar")
                        .variant(ButtonVariant::Ghost)
                        .disabled(!can)
                        .on_click(act(this, move |w| w.reroute(around.clone()))),
                ),
        )
        .child(muted(
            "Arrastra los cuadros de los quiebres en el plano para mover el recorrido; al soltar se ajusta a la cuadrícula. «Reenrutar» busca un recorrido en ángulo recto que esquive los demás equipos. Elevaciones y accesorios: «Editar la línea».",
            cx,
        ))
        .into_any_element()
}

pub fn hydraulics(w: &PlantWindow, c: &Connection, plant: &Plant, cx: &App) -> AnyElement {
    let sim = w.sim.driver.simulation();
    let s = sim.pipe_state(&c.id);
    let p = &plant.project;
    let mut lines = if s.lps > 0.0 {
        vec![
            format!("Caudal: {:.3} L/s ({:.2} m³/h)", s.lps, s.lps * 3.6),
            format!("Velocidad: {:.2} m/s", s.velocity),
            format!(
                "Reynolds: {:.0} ({})",
                s.reynolds,
                if s.reynolds < 2300.0 {
                    "laminar"
                } else if s.reynolds < 4000.0 {
                    "transición"
                } else {
                    "turbulento"
                }
            ),
            format!("Caída de presión: {:.2} kPa", s.dp_pa / 1000.0),
            format!("Presión a la entrada: {:.2} bar", s.pressure_pa / 1e5),
            format!("Tránsito: {:.1} s", s.transit_s),
        ]
    } else {
        vec!["Sin caudal en este paso.".to_string()]
    };
    if let Some(d) = p.line_data(c) {
        lines.push(format!(
            "Volumen: {:.2} L · DI {:.1} mm",
            d.volume_l, d.inner_mm
        ));
        let (lo, hi) = d.service.velocity_range();
        lines.push(format!(
            "Velocidad recomendada para {}: {lo}–{hi} m/s",
            d.service.label()
        ));
    }
    let pumps = [&c.from.element_id, &c.to.element_id]
        .into_iter()
        .filter_map(|id| p.equipment(id))
        .filter(|e| e.kind == EquipmentKind::Pump);
    for pump in pumps {
        if let Some(n) = sim.npsh_m(&pump.id) {
            lines.push(format!(
                "NPSH disponible en {}: {n:.1} m (requerido 2 m)",
                pump.tag
            ));
        }
    }
    let loss = plant.pipe_loss_l(&c.id);
    if loss > 0.0 {
        lines.push(format!("Merma acumulada por fugas: {loss:.2} L"));
    }
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(rows(lines))
        .child(muted(
            "El caudal sale del punto de operación de la bomba (su curva H–Q contra la ruta).",
            cx,
        ))
        .into_any_element()
}

pub fn thermal(w: &PlantWindow, c: &Connection, plant: &Plant, cx: &App) -> AnyElement {
    let Some(s) = c.spec.as_ref() else {
        return muted("Sin especificación.", cx).into_any_element();
    };
    let held = w.sim.driver.simulation().pipe_temp_c(&c.id);
    let mut lines = vec![
        format!("Aislamiento: {}", s.insulation.label()),
        format!("Espesor: {} mm", s.insulation_mm),
        format!("Traceado: {}", if s.traced { "sí" } else { "no" }),
        format!("Temperatura de operación: {} °C", s.operating_temp_c),
        format!("Lo que retiene la línea: {held:.1} °C"),
    ];
    if let Some(f) = s.service.freezes_at_c() {
        lines.push(format!("Se congela a {f} °C"));
    }
    let class = plant.project.pipe_class(&s.class_id);
    if let Some(k) = class {
        lines.push(format!(
            "La clase admite de {} a {} °C",
            k.min_temp_c, k.max_temp_c
        ));
    }
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(rows(lines))
        .child(muted(
            "Pierde calor por U·A·ΔT: U = 10 W/(m²·K) desnuda y 1 W/(m²·K) aislada.",
            cx,
        ))
        .into_any_element()
}
