//! Tendencia guardada en una rejilla común (se sostiene el último valor) para superponer series
//! en un `LineChart`: por corrida (x en s simulados) o por fecha entre corridas (x en ms UTC).
//! Arrastrar sobre la gráfica acerca; doble clic muestra todo (lo hace Ely).

use brew_db::history::Trend;
use ely_gpui_component::charts::{LineChart, Series};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::views::format;

const POINTS: usize = 120;

/// Valor sostenido en `t`: el último punto en o antes de `t` (o el primero).
fn held(points: &[(f64, f64)], t: f64) -> f64 {
    let i = points.partition_point(|p| p.0 <= t);
    let v = points[i.saturating_sub(1)].1;
    if v.is_finite() {
        v.clamp(-1e30, 1e30)
    } else {
        0.0
    }
}

/// `span`: el tramo del eje (sin él, de la primera a la última lectura); `label` escribe x.
pub(super) fn chart(
    id: &'static str,
    series: &[(String, &Trend)],
    span: Option<(f64, f64)>,
    label: fn(f64) -> String,
    empty: &'static str,
) -> AnyElement {
    let drawn: Vec<_> = series
        .iter()
        .filter(|(_, t)| !t.points.is_empty())
        .collect();
    if drawn.is_empty() {
        return div().text_sm().child(empty).into_any_element();
    }
    let (start, end) = span.unwrap_or_else(|| {
        let first = drawn
            .iter()
            .filter_map(|(_, t)| t.points.first().map(|p| p.0));
        let last = drawn
            .iter()
            .filter_map(|(_, t)| t.points.last().map(|p| p.0));
        (first.fold(f64::MAX, f64::min), last.fold(0.0, f64::max))
    });
    let grid: Vec<f64> = (0..POINTS)
        .map(|i| start + (end - start) * i as f64 / (POINTS - 1) as f64)
        .collect();
    let chart = drawn
        .iter()
        .fold(
            LineChart::new(id, grid.iter().map(|t| label(*t))),
            |c, (name, t)| {
                c.series(Series::new(
                    name.clone(),
                    grid.iter().map(|g| held(&t.points, *g)),
                ))
            },
        )
        .format(format::number)
        .zoom();
    div().h(px(260.0)).child(chart).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_the_last_value() {
        let p = [(0.0, 1.0), (10.0, 2.0)];
        assert_eq!(
            (held(&p, 5.0), held(&p, 10.0), held(&p, 99.0)),
            (1.0, 2.0, 2.0)
        );
        assert_eq!(
            (format::clock(75.0), format::clock(3725.0)),
            ("1:15".into(), "1:02:05".into())
        );
    }
}
