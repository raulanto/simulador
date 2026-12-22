//! «estadisticas» (resumen) y «estadisticas recurso P-101»: lo responde la interfaz con el
//! reporte de la corrida (`stats::report`).

use super::{ConsoleError, Request};
use crate::Project;
use crate::plant::Plant;
use crate::stats::{Category, Row, report};

fn line(r: &Row) -> String {
    format!(
        "{} · {} = {:.2} {}",
        r.category.label(),
        r.label(),
        r.value,
        r.unit
    )
    .trim_end()
    .to_string()
}

/// La respuesta: sin tag, entidades y utilización de cada recurso; con tag, todo lo de ese
/// equipo o nodo.
pub fn answer(plant: &Plant, tag: Option<&str>) -> Vec<String> {
    let r = report(plant, None);
    let mut out = vec![format!("Medido: {:.0} s", r.time_s)];
    out.extend(
        r.rows
            .iter()
            .filter(|row| match tag {
                Some(t) => row.subject.eq_ignore_ascii_case(t),
                None => {
                    row.category == Category::Entities
                        || (row.category == Category::Resources && row.key.ends_with("/uso"))
                }
            })
            .map(line),
    );
    out
}

pub(super) fn parse(rest: &[&str], project: &Project) -> Result<Request, ConsoleError> {
    match rest {
        [] => Ok(Request::Stats(None)),
        ["recurso", tag] => project
            .equipment
            .iter()
            .find(|e| e.tag.eq_ignore_ascii_case(tag))
            .map(|e| e.tag.clone())
            .or_else(|| {
                project
                    .sequences
                    .iter()
                    .flat_map(|s| &s.steps)
                    .find(|s| s.label.eq_ignore_ascii_case(tag))
                    .map(|s| s.label.clone())
            })
            .map(|t| Request::Stats(Some(t)))
            .ok_or_else(|| ConsoleError::UnknownTag((*tag).into())),
        ["recurso"] => Err(ConsoleError::Missing("el tag del recurso")),
        [other, ..] => Err(ConsoleError::Invalid((*other).into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_or_one_resource() {
        let p = crate::test_support::project();
        let tag = p.equipment[0].tag.clone();
        assert_eq!(parse(&[], &p), Ok(Request::Stats(None)));
        assert_eq!(
            parse(&["recurso", &tag.to_lowercase()], &p),
            Ok(Request::Stats(Some(tag)))
        );
        assert!(parse(&["recurso", "nada"], &p).is_err());
    }
}
