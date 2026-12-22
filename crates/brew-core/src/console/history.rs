//! «historial corridas», «historial exportar CORRIDA» y «historial tag TT-101 [DESDE [HASTA]]»
//! (ADR 0009). Las fechas son UTC: «2026-12-22» o «2026-12-22T10:30». Lo responde la interfaz,
//! que tiene la base.

use super::{ConsoleError, Request};
use crate::Project;

#[derive(Debug, Clone, PartialEq)]
pub enum HistoryRequest {
    Runs,
    Export(String),
    /// Tendencia de un tag entre dos marcas en ms UTC (sin ellas, las últimas 24 h).
    Tag {
        tag: String,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
    },
}

/// Fecha o fecha y hora UTC a ms.
fn moment(s: &str) -> Result<i64, ConsoleError> {
    let bad = || ConsoleError::Invalid(format!("{s} (usa 2026-12-22 o 2026-12-22T10:30)"));
    if let Ok(t) = s.parse::<jiff::Timestamp>() {
        return Ok(t.as_millisecond());
    }
    let dt = s
        .parse::<jiff::civil::DateTime>()
        .or_else(|_| {
            s.parse::<jiff::civil::Date>()
                .map(|d| d.to_datetime(jiff::civil::Time::midnight()))
        })
        .map_err(|_| bad())?;
    dt.to_zoned(jiff::tz::TimeZone::UTC)
        .map(|z| z.timestamp().as_millisecond())
        .map_err(|_| bad())
}

pub(super) fn parse(rest: &[&str], project: &Project) -> Result<Request, ConsoleError> {
    let req = match rest {
        ["corridas"] | [] => HistoryRequest::Runs,
        ["exportar", run] => HistoryRequest::Export((*run).into()),
        ["exportar"] => return Err(ConsoleError::Missing("la corrida")),
        ["tag", tag, range @ ..] if range.len() <= 2 => {
            let tag = project
                .sensors
                .iter()
                .find(|s| s.tag.eq_ignore_ascii_case(tag))
                .map(|s| s.tag.clone())
                .ok_or_else(|| ConsoleError::UnknownTag((*tag).into()))?;
            HistoryRequest::Tag {
                tag,
                from_ms: range.first().map(|s| moment(s)).transpose()?,
                to_ms: range.get(1).map(|s| moment(s)).transpose()?,
            }
        }
        ["tag"] => return Err(ConsoleError::Missing("el tag")),
        [other, ..] => return Err(ConsoleError::Invalid((*other).into())),
    };
    Ok(Request::History(req))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_export_and_a_tag_between_dates() {
        let p = crate::test_support::project();
        let tag = p.sensors[0].tag.clone();
        assert_eq!(
            parse(&["corridas"], &p),
            Ok(Request::History(HistoryRequest::Runs))
        );
        assert_eq!(
            parse(&["exportar", "int-1"], &p),
            Ok(Request::History(HistoryRequest::Export("int-1".into())))
        );
        let Ok(Request::History(HistoryRequest::Tag { from_ms, to_ms, .. })) =
            parse(&["tag", &tag, "2026-01-01", "2026-01-01T12:00"], &p)
        else {
            panic!("debió leer el tag y las fechas")
        };
        assert_eq!(to_ms.zip(from_ms).map(|(b, a)| b - a), Some(12 * 3_600_000));
        assert!(parse(&["tag", "NADA"], &p).is_err());
        assert!(parse(&["tag", &tag, "ayer"], &p).is_err());
    }
}
