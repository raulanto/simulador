//! Tendencia guardada: los tags elegidos de las corridas elegidas, en una rejilla común de
//! tiempo simulado (se sostiene el último valor), para superponer corridas en un `LineChart`.

use brew_db::history::Trend;
use ely_gpui_component::charts::{LineChart, Series};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

const POINTS: usize = 120;

fn clock(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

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

pub(super) fn chart(series: &[(String, &Trend)]) -> AnyElement {
    let drawn: Vec<_> = series
        .iter()
        .filter(|(_, t)| !t.points.is_empty())
        .collect();
    if drawn.is_empty() {
        return div()
            .text_sm()
            .child("Elige una corrida con lecturas y un tag para ver su tendencia.")
            .into_any_element();
    }
    let end = drawn
        .iter()
        .filter_map(|(_, t)| t.points.last().map(|p| p.0))
        .fold(0.0, f64::max);
    let grid: Vec<f64> = (0..POINTS)
        .map(|i| end * i as f64 / (POINTS - 1) as f64)
        .collect();
    let chart = drawn.iter().fold(
        LineChart::new("hist-tendencia", grid.iter().map(|t| clock(*t))),
        |c, (name, t)| {
            c.series(Series::new(
                format!("{name} ({})", t.level),
                grid.iter().map(|g| held(&t.points, *g)),
            ))
        },
    );
    div().h(px(240.0)).child(chart).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_the_last_value_and_formats_the_clock() {
        let p = [(0.0, 1.0), (10.0, 2.0)];
        assert_eq!(
            (held(&p, 5.0), held(&p, 10.0), held(&p, 99.0)),
            (1.0, 2.0, 2.0)
        );
        assert_eq!(
            (clock(75.0), clock(3725.0)),
            ("1:15".into(), "1:02:05".into())
        );
    }
}
