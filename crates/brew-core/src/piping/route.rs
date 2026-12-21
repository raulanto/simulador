//! Recorrido de una línea en el plano: de la salida del equipo de origen (a la derecha si no
//! está girado) a la entrada del de destino, por sus quiebres (o en codo si no tiene), con su largo real y sus codos.

use crate::connection::Connection;
use crate::project::Project;
use crate::units::PositionMm;

/// Puntos del recorrido en mm del plano. `None` si falta un extremo.
pub fn points(project: &Project, c: &Connection) -> Option<Vec<PositionMm>> {
    let end = |id, out: bool| {
        let e = project.equipment(id)?;
        Some(crate::style::orient::port_point(e, out, 0.5, (0.0, 0.0)))
    };
    let (a, sa) = end(&c.from.element_id, true)?;
    let (b, sb) = end(&c.to.element_id, false)?;
    Some(between(
        a,
        sa,
        b,
        sb,
        c.spec.as_ref().map_or(&[], |s| &s.waypoints),
    ))
}

/// Recorrido entre dos puertos: por los quiebres o, sin quiebres, en codo según el lado de
/// donde sale cada uno (un equipo girado saca la tubería por arriba o por abajo).
pub fn between(
    a: PositionMm,
    sa: crate::style::orient::Side,
    b: PositionMm,
    sb: crate::style::orient::Side,
    waypoints: &[PositionMm],
) -> Vec<PositionMm> {
    if waypoints.is_empty() {
        crate::style::orient::elbow(a, sa, b, sb)
    } else {
        through(a, b, waypoints)
    }
}

/// Recorrido de `a` a `b` por los quiebres; sin quiebres, un codo a media distancia.
pub fn through(a: PositionMm, b: PositionMm, waypoints: &[PositionMm]) -> Vec<PositionMm> {
    let mut out = vec![a];
    if waypoints.is_empty() {
        let mid = (a.x + b.x) / 2.0;
        out.push(PositionMm { x: mid, y: a.y });
        out.push(PositionMm { x: mid, y: b.y });
    } else {
        out.extend_from_slice(waypoints);
    }
    out.push(b);
    out.dedup_by(|p, q| (p.x - q.x).abs() < 1e-6 && (p.y - q.y).abs() < 1e-6);
    out
}

/// Largo en planta, mm.
pub fn plan_length_mm(points: &[PositionMm]) -> f64 {
    points
        .windows(2)
        .map(|w| crate::layout::measure::distance(w[0], w[1]))
        .sum()
}

/// Cambios de dirección del recorrido: cada uno es un codo de 90° (o de 45° si gira menos de
/// 60°). Devuelve (codos de 90°, codos de 45°).
pub fn elbows(points: &[PositionMm]) -> (u32, u32) {
    let (mut e90, mut e45) = (0, 0);
    for w in points.windows(3) {
        let (ax, ay) = (w[1].x - w[0].x, w[1].y - w[0].y);
        let (bx, by) = (w[2].x - w[1].x, w[2].y - w[1].y);
        let (la, lb) = (ax.hypot(ay), bx.hypot(by));
        if la < 1e-6 || lb < 1e-6 {
            continue;
        }
        let cos = ((ax * bx + ay * by) / (la * lb)).clamp(-1.0, 1.0);
        let deg = cos.acos().to_degrees();
        if deg < 1.0 {
            continue;
        }
        if deg < 60.0 {
            e45 += 1;
        } else {
            e90 += 1;
        }
    }
    (e90, e45)
}

/// Lo que da el recorrido de una línea: largo total con la diferencia de altura, desnivel y codos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RouteInfo {
    pub plan_mm: f64,
    pub length_mm: f64,
    /// Altura del destino menos la del origen, mm.
    pub rise_mm: f64,
    pub elbows_90: u32,
    pub elbows_45: u32,
}

pub fn info(project: &Project, c: &Connection) -> Option<RouteInfo> {
    let pts = points(project, c)?;
    let plan_mm = plan_length_mm(&pts);
    let rise_mm = c
        .spec
        .as_ref()
        .map_or(0.0, |s| s.elevation_to_mm - s.elevation_from_mm);
    let (elbows_90, elbows_45) = elbows(&pts);
    Some(RouteInfo {
        plan_mm,
        length_mm: plan_mm + rise_mm.abs(),
        rise_mm,
        elbows_90,
        elbows_45,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> PositionMm {
        PositionMm { x, y }
    }

    #[test]
    fn elbow_route_has_two_bends_and_its_length() {
        let pts = through(p(0.0, 0.0), p(1000.0, 500.0), &[]);
        assert_eq!(pts.len(), 4);
        assert_eq!(elbows(&pts), (2, 0));
        assert!((plan_length_mm(&pts) - 1500.0).abs() < 1e-9);
        let straight = through(p(0.0, 0.0), p(1000.0, 0.0), &[]);
        assert_eq!(elbows(&straight), (0, 0));
        let diagonal = through(p(0.0, 0.0), p(2000.0, 1000.0), &[p(1000.0, 0.0)]);
        assert_eq!(elbows(&diagonal), (0, 1));
    }
}
