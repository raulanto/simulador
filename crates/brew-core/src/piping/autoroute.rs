//! Ruteo ortogonal automático: busca el recorrido de tramos horizontales y verticales más corto
//! (con castigo por cada codo) que no atraviesa ningún otro equipo, con un margen alrededor.
//! No es un buscador de laberintos: prueba recorridos en «Z» por líneas candidatas (el punto
//! medio y los bordes de los equipos), que bastan para un plano de planta.

use crate::connection::Connection;
use crate::project::Project;
use crate::style::orient::{Side, port_point};
use crate::units::PositionMm;

/// Separación de la tubería a los equipos, mm.
const CLEARANCE_MM: f64 = 150.0;
/// Castigo por codo, en mm de largo equivalente.
const BEND_MM: f64 = 300.0;

type Rect = (f64, f64, f64, f64);

fn p(x: f64, y: f64) -> PositionMm {
    PositionMm { x, y }
}

/// El punto a `CLEARANCE_MM` del puerto, hacia afuera de su lado.
fn stub(a: PositionMm, side: Side) -> PositionMm {
    match side {
        Side::Left => p(a.x - CLEARANCE_MM, a.y),
        Side::Right => p(a.x + CLEARANCE_MM, a.y),
        Side::Top => p(a.x, a.y - CLEARANCE_MM),
        Side::Bottom => p(a.x, a.y + CLEARANCE_MM),
    }
}

/// Si el tramo horizontal o vertical de `a` a `b` toca el rectángulo.
fn hits((x0, y0, x1, y1): Rect, a: PositionMm, b: PositionMm) -> bool {
    let (lx, hx) = (a.x.min(b.x), a.x.max(b.x));
    let (ly, hy) = (a.y.min(b.y), a.y.max(b.y));
    lx < x1 && hx > x0 && ly < y1 && hy > y0
}

fn cost(points: &[PositionMm]) -> f64 {
    let len: f64 = points
        .windows(2)
        .map(|w| (w[1].x - w[0].x).abs() + (w[1].y - w[0].y).abs())
        .sum();
    len + BEND_MM * points.len().saturating_sub(2) as f64
}

/// Quiebres (sin los extremos) del mejor recorrido de `a` a `b` que esquiva `obstacles`, o
/// `None` si ninguno de los que prueba pasa libre.
pub fn route_around(
    (a, sa): (PositionMm, Side),
    (b, sb): (PositionMm, Side),
    obstacles: &[Rect],
) -> Option<Vec<PositionMm>> {
    let (a1, b1) = (stub(a, sa), stub(b, sb));
    let grow = |(x0, y0, x1, y1): Rect| {
        let m = CLEARANCE_MM - 1.0;
        (x0 - m, y0 - m, x1 + m, y1 + m)
    };
    let blocked: Vec<Rect> = obstacles.iter().copied().map(grow).collect();
    let mut xs = vec![(a1.x + b1.x) / 2.0, a1.x, b1.x];
    let mut ys = vec![(a1.y + b1.y) / 2.0, a1.y, b1.y];
    for (x0, y0, x1, y1) in &blocked {
        xs.extend([*x0, *x1]);
        ys.extend([*y0, *y1]);
    }
    let horizontal = xs.iter().map(|&x| vec![a1, p(x, a1.y), p(x, b1.y), b1]);
    let vertical = ys.iter().map(|&y| vec![a1, p(a1.x, y), p(b1.x, y), b1]);
    horizontal
        .chain(vertical)
        .map(|mid| {
            let mut all = vec![a];
            all.extend(mid);
            all.push(b);
            all.dedup_by(|q, r| (q.x - r.x).abs() < 1e-6 && (q.y - r.y).abs() < 1e-6);
            all
        })
        .filter(|all| {
            all.windows(2)
                .all(|s| !blocked.iter().any(|r| hits(*r, s[0], s[1])))
        })
        .min_by(|x, y| cost(x).total_cmp(&cost(y)))
        .map(|all| all[1..all.len() - 1].to_vec())
}

/// Quiebres que esquivan los demás equipos del proyecto para la línea `c`.
pub fn reroute(project: &Project, c: &Connection) -> Option<Vec<PositionMm>> {
    let end = |id, out| {
        let e = project.equipment(id)?;
        Some(port_point(e, out, 0.5, (0.0, 0.0)))
    };
    let (from, to) = (
        end(&c.from.element_id, true)?,
        end(&c.to.element_id, false)?,
    );
    let obstacles: Vec<Rect> = project
        .equipment
        .iter()
        .filter(|e| e.id != c.from.element_id && e.id != c.to.element_id && !e.style.hidden)
        .map(|e| {
            let (x, y) = (e.position.x, e.position.y);
            (x, y, x + e.size.width, y + e.size.height)
        })
        .collect();
    route_around(from, to, &obstacles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_around_a_box_in_the_way() {
        let a = (p(0.0, 0.0), Side::Right);
        let b = (p(3000.0, 0.0), Side::Left);
        assert_eq!(route_around(a, b, &[]).map(|w| w.len()), Some(2));
        let wall = (1000.0, -500.0, 2000.0, 500.0);
        let Some(w) = route_around(a, b, &[wall]) else {
            panic!("sin recorrido")
        };
        let mut all = vec![a.0];
        all.extend(w);
        all.push(b.0);
        let grown = (851.0, -649.0, 2149.0, 649.0);
        assert!(all.windows(2).all(|s| !hits(grown, s[0], s[1])), "{all:?}");
        assert!(all.windows(2).all(|s| s[0].x == s[1].x || s[0].y == s[1].y));
    }
}
