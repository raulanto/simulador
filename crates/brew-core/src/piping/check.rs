//! Validaciones de diseño de las líneas: errores que impiden guardar y avisos de diseño.

use super::{Fitting, PipeSpec, route};
use crate::connection::{Connection, PortKind};
use crate::equipment::EquipmentKind;
use crate::id::ElementId;
use crate::project::Project;
use crate::units::PositionMm;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Impide guardar la línea.
    Error,
    /// Aviso de diseño: se guarda, pero conviene corregirlo.
    Warning,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DesignProblem {
    pub connection_id: ElementId,
    /// Campo de `PipeSpec` que lo causa, o `route` y `service`.
    pub field: &'static str,
    pub level: Level,
    pub text: String,
}

/// Errores de la especificación sola (sin mirar el resto del plano), por campo.
pub fn spec_errors(p: &Project, spec: &PipeSpec) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    match p.pipe_class(&spec.class_id) {
        None => out.push(("class_id", format!("no hay clase {}", spec.class_id))),
        Some(c) if c.standard.inner_mm(spec.dn).is_none() => out.push((
            "dn",
            format!("DN {} no está en {}", spec.dn, c.standard.label()),
        )),
        Some(_) => {}
    }
    let finite = [
        ("design_bar", spec.design_bar),
        ("operating_bar", spec.operating_bar),
        ("insulation_mm", spec.insulation_mm),
        ("slope_pct", spec.slope_pct),
    ];
    for (f, v) in finite {
        if !(v.is_finite() && v >= 0.0) {
            out.push((f, "debe ser un número de 0 en adelante".into()));
        }
    }
    for (f, v) in [
        ("design_temp_c", spec.design_temp_c),
        ("operating_temp_c", spec.operating_temp_c),
        ("elevation_from_mm", spec.elevation_from_mm),
        ("elevation_to_mm", spec.elevation_to_mm),
    ] {
        if !v.is_finite() {
            out.push((f, "no es un número".into()));
        }
    }
    if spec
        .waypoints
        .iter()
        .any(|w| !(w.x.is_finite() && w.y.is_finite()))
    {
        out.push((
            "waypoints",
            "un quiebre no tiene coordenadas válidas".into(),
        ));
    }
    out
}

/// Todos los problemas de diseño de las tuberías del proyecto.
pub fn problems(p: &Project) -> Vec<DesignProblem> {
    let mut out = Vec::new();
    let fluid: Vec<&Connection> = p.connections.iter().filter(|c| is_fluid(p, c)).collect();
    for c in &fluid {
        let mut push = |field, level, text: String| {
            out.push(DesignProblem {
                connection_id: c.id.clone(),
                field,
                level,
                text,
            });
        };
        let Some(spec) = &c.spec else {
            push(
                "number",
                Level::Warning,
                "línea sin especificación ni designación".into(),
            );
            continue;
        };
        for (f, t) in spec_errors(p, spec) {
            push(f, Level::Error, t);
        }
        line_warnings(p, c, spec, &mut push);
        for t in super::reducer::missing(p, c, spec) {
            push("dn", Level::Warning, t);
        }
    }
    let names: Vec<(ElementId, String)> = fluid
        .iter()
        .filter_map(|c| Some((c.id.clone(), p.designation(c)?)))
        .collect();
    for (id, n) in &names {
        if names.iter().filter(|(_, m)| m == n).count() > 1 {
            out.push(DesignProblem {
                connection_id: id.clone(),
                field: "number",
                level: Level::Error,
                text: format!("la designación {n} está repetida"),
            });
        }
    }
    crossings(p, &fluid, &mut out);
    out
}

fn is_fluid(p: &Project, c: &Connection) -> bool {
    p.equipment(&c.from.element_id)
        .and_then(|e| e.ports.iter().find(|x| x.id == c.from.port_id))
        .is_none_or(|port| port.kind == PortKind::Fluid)
}

fn line_warnings(
    p: &Project,
    c: &Connection,
    spec: &PipeSpec,
    push: &mut impl FnMut(&'static str, Level, String),
) {
    if spec.number == 0 {
        push("number", Level::Warning, "la línea no tiene número".into());
    }
    let Some(class) = p.pipe_class(&spec.class_id) else {
        return;
    };
    if class.pn < spec.design_bar {
        push(
            "design_bar",
            Level::Warning,
            format!(
                "PN {} menor que la presión de diseño ({} bar)",
                class.pn, spec.design_bar
            ),
        );
    }
    if spec.operating_bar > spec.design_bar {
        push(
            "operating_bar",
            Level::Warning,
            "la operación pasa la presión de diseño".into(),
        );
    }
    if spec.operating_temp_c > spec.design_temp_c {
        push(
            "operating_temp_c",
            Level::Warning,
            "la operación pasa la temperatura de diseño".into(),
        );
    }
    for t in [spec.operating_temp_c, spec.design_temp_c] {
        if let Some(why) = class.unfit(spec.service, t) {
            push("class_id", Level::Warning, why);
            break;
        }
    }
    if spec.service.hygienic() && spec.slope_pct < 1.0 {
        push(
            "slope_pct",
            Level::Warning,
            "una línea sanitaria pide al menos 1 % de pendiente para drenar (ASME BPE)".into(),
        );
    }
    let inner = class.standard.inner_mm(spec.dn).unwrap_or(0.0);
    if let Some(q) = design_flow(p, c) {
        let v = super::hydraulics::velocity(q, inner / 1000.0);
        let (lo, hi) = spec.service.velocity_range();
        if v < lo || v > hi {
            push(
                "dn",
                Level::Warning,
                format!("{v:.2} m/s al caudal de diseño; se recomienda de {lo} a {hi} m/s"),
            );
        }
    }
    let reducer = spec.fittings.iter().any(|f| f.fitting == Fitting::Reducer);
    for end in [&c.from.element_id, &c.to.element_id] {
        let Some(e) = p.equipment(end) else { continue };
        let dn = p.component_of(e).and_then(|t| t.design.dn);
        if let Some(dn) = dn.filter(|d| *d != u32::from(spec.dn))
            && !reducer
        {
            push(
                "fittings",
                Level::Warning,
                format!(
                    "{} es DN {dn} y la línea DN {}: falta una reducción",
                    e.tag, spec.dn
                ),
            );
        }
    }
    let dead_end = p.equipment(&c.to.element_id).is_some_and(|e| {
        e.kind == EquipmentKind::Valve && !p.connections.iter().any(|o| o.from.element_id == e.id)
    });
    if dead_end && spec.service.hygienic() {
        let len = route::info(p, c).map_or(0.0, |r| r.length_mm);
        if len > 2.0 * inner {
            push(
                "route",
                Level::Warning,
                format!(
                    "tramo muerto de {:.0} mm hacia una válvula sin salida (ASME BPE pide ≤ 2·D = {:.0} mm)",
                    len,
                    2.0 * inner
                ),
            );
        }
    }
}

/// Caudal de diseño: el nominal de una bomba en un extremo.
fn design_flow(p: &Project, c: &Connection) -> Option<f64> {
    [&c.from.element_id, &c.to.element_id]
        .into_iter()
        .find_map(|id| {
            let e = p.equipment(id).filter(|e| e.kind == EquipmentKind::Pump)?;
            p.component_of(e)?.design.rated_flow_lps
        })
}

fn crossings(p: &Project, lines: &[&Connection], out: &mut Vec<DesignProblem>) {
    let routes: Vec<(&Connection, Vec<PositionMm>)> = lines
        .iter()
        .filter_map(|c| Some((*c, route::points(p, c)?)))
        .collect();
    for (i, (a, pa)) in routes.iter().enumerate() {
        for (b, pb) in routes.iter().skip(i + 1) {
            let marked = |c: &Connection| c.spec.as_ref().is_some_and(|s| s.crossing_marked);
            if marked(a) || marked(b) || share_end(a, b) {
                continue;
            }
            if cross(pa, pb) {
                out.push(DesignProblem {
                    connection_id: a.id.clone(),
                    field: "route",
                    level: Level::Warning,
                    text: format!("cruza la línea {} sin indicar el cruce", b.id),
                });
            }
        }
    }
}

fn share_end(a: &Connection, b: &Connection) -> bool {
    let ends = |c: &Connection| [c.from.element_id.clone(), c.to.element_id.clone()];
    ends(a).iter().any(|e| ends(b).contains(e))
}

fn cross(a: &[PositionMm], b: &[PositionMm]) -> bool {
    a.windows(2)
        .any(|s| b.windows(2).any(|t| segments_cross(s[0], s[1], t[0], t[1])))
}

/// Cruce estricto de dos segmentos (tocarse en un extremo no cuenta).
pub(crate) fn segments_cross(a: PositionMm, b: PositionMm, c: PositionMm, d: PositionMm) -> bool {
    let o = |p: PositionMm, q: PositionMm, r: PositionMm| {
        (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x)
    };
    let (d1, d2, d3, d4) = (o(a, b, c), o(a, b, d), o(c, d, a), o(c, d, b));
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_segments() {
        let p = |x, y| PositionMm { x, y };
        assert!(segments_cross(
            p(0., 0.),
            p(10., 10.),
            p(0., 10.),
            p(10., 0.)
        ));
        assert!(!segments_cross(
            p(0., 0.),
            p(10., 0.),
            p(0., 5.),
            p(10., 5.)
        ));
        assert!(!segments_cross(
            p(0., 0.),
            p(10., 0.),
            p(10., 0.),
            p(10., 5.)
        ));
    }
}
