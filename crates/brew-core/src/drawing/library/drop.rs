//! Qué orden sale de soltar un símbolo del banco en un punto del plano: un equipo o una marca
//! se colocan ahí; un instrumento se monta en el equipo de debajo o en la tubería más cercana.

use super::{Place, symbol};
use crate::command::EditCommand;
use crate::id::ElementId;
use crate::project::Project;
use crate::units::PositionMm;

/// A cuánto (mm) de una tubería se puede soltar un instrumento para montarlo en ella.
const PIPE_REACH_MM: f64 = 150.0;

/// La orden para soltar `key` en `at`, o por qué no se puede.
pub fn command_at(p: &Project, key: &str, at: PositionMm) -> Result<EditCommand, String> {
    let s = symbol(key).ok_or_else(|| format!("no hay símbolo «{key}»"))?;
    let Place::Instrument(kind) = s.place else {
        return Ok(EditCommand::PlaceSymbol {
            key: key.to_string(),
            position: at,
        });
    };
    let instrument_id = p
        .instruments
        .iter()
        .find(|i| i.variable == kind)
        .map(|i| i.id.clone())
        .ok_or_else(|| format!("el catálogo no tiene instrumentos de {}", kind.label()))?;
    if let Some(e) = equipment_under(p, at) {
        return Ok(EditCommand::AddSensor {
            instrument_id,
            equipment_id: e,
        });
    }
    match pipe_near(p, at) {
        Some((connection_id, at_pct)) => Ok(EditCommand::AddSensorOnPipe {
            instrument_id,
            connection_id,
            at_pct,
        }),
        None => Err(format!(
            "{}: suéltalo sobre un equipo o una tubería",
            s.name
        )),
    }
}

/// El equipo de más arriba que contiene el punto.
fn equipment_under(p: &Project, at: PositionMm) -> Option<ElementId> {
    p.equipment
        .iter()
        .rev()
        .find(|e| {
            let (x, y) = (at.x - e.position.x, at.y - e.position.y);
            (0.0..=e.size.width).contains(&x) && (0.0..=e.size.height).contains(&y)
        })
        .map(|e| e.id.clone())
}

/// La tubería más cercana a menos de `PIPE_REACH_MM` y el punto sobre ella, en % del largo.
fn pipe_near(p: &Project, at: PositionMm) -> Option<(ElementId, f64)> {
    let mut best: Option<(f64, ElementId, f64)> = None;
    for c in &p.connections {
        let Some(pts) = crate::piping::route::points(p, c) else {
            continue;
        };
        let total: f64 = pts.windows(2).map(|w| seg_len(w[0], w[1])).sum();
        if total <= 0.0 {
            continue;
        }
        let mut run = 0.0;
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let len = seg_len(a, b);
            let t = if len > 0.0 {
                (((at.x - a.x) * (b.x - a.x) + (at.y - a.y) * (b.y - a.y)) / (len * len))
                    .clamp(0.0, 1.0)
            } else {
                0.0
            };
            let q = PositionMm {
                x: a.x + t * (b.x - a.x),
                y: a.y + t * (b.y - a.y),
            };
            let d = seg_len(q, at);
            if d <= PIPE_REACH_MM && best.as_ref().is_none_or(|(bd, ..)| d < *bd) {
                best = Some((d, c.id.clone(), 100.0 * (run + t * len) / total));
            }
            run += len;
        }
    }
    best.map(|(_, id, pct)| (id, pct.round()))
}

fn seg_len(a: PositionMm, b: PositionMm) -> f64 {
    (b.x - a.x).hypot(b.y - a.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::project;

    #[test]
    fn an_instrument_goes_to_the_equipment_under_it_or_the_nearest_pipe() {
        let mut p = project();
        // Los dos tanques del fixture se enciman: el segundo, lejos.
        p.equipment[1].position = PositionMm { x: 3000.0, y: 0.0 };
        let e = &p.equipment[0];
        let inside = PositionMm {
            x: e.position.x + 1.0,
            y: e.position.y + 1.0,
        };
        assert!(matches!(
            command_at(&p, "tt", inside),
            Ok(EditCommand::AddSensor { equipment_id, .. }) if equipment_id == e.id
        ));
        let far = PositionMm {
            x: -90_000.0,
            y: -90_000.0,
        };
        assert!(command_at(&p, "tt", far).is_err());
        assert!(matches!(
            command_at(&p, "valvula-bola", far),
            Ok(EditCommand::PlaceSymbol { .. })
        ));
        if let Some(c) = p.connections.first() {
            let pts = crate::piping::route::points(&p, c).unwrap_or_default();
            if let [a, b, ..] = pts.as_slice() {
                let mid = PositionMm {
                    x: (a.x + b.x) / 2.0,
                    y: (a.y + b.y) / 2.0 + 20.0,
                };
                if equipment_under(&p, mid).is_none() {
                    assert!(matches!(
                        command_at(&p, "ft", mid),
                        Ok(EditCommand::AddSensorOnPipe { connection_id, .. }) if connection_id == c.id
                    ));
                }
            }
        }
    }
}
