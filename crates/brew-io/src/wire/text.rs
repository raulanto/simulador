//! JSON y CSV de una muestra, escritos a mano: son planos y no justifican una dependencia.

use crate::sample::Sample;

pub const CSV_HEADER: &str = "ts,tag,value,unit,quality,ne107,seq";

/// Cadena JSON con comillas, barras y controles escapados.
fn quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// JSON no tiene NaN ni infinito: van como null.
fn number(v: f64) -> String {
    if v.is_finite() {
        format!("{v}")
    } else {
        "null".into()
    }
}

pub fn json(s: &Sample) -> String {
    format!(
        "{{\"tag\":{},\"value\":{},\"unit\":{},\"quality\":\"{}\",\"ne107\":\"{}\",\"ts\":\"{}\",\"seq\":{}}}",
        quoted(&s.tag),
        number(s.value),
        quoted(s.ucum),
        s.quality(),
        s.status.code(),
        s.at,
        s.seq
    )
}

/// Una fila CSV (RFC 4180): el tag va entre comillas si trae comas o comillas.
pub fn csv(s: &Sample) -> String {
    let tag = if s.tag.contains([',', '"', '\n']) {
        format!("\"{}\"", s.tag.replace('"', "\"\""))
    } else {
        s.tag.clone()
    };
    let value = if s.value.is_finite() {
        s.value.to_string()
    } else {
        String::new()
    };
    format!(
        "{},{tag},{value},{},{},{},{}",
        s.at,
        s.ucum,
        s.quality(),
        s.status.code(),
        s.seq
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use brew_core::{ElementId, Ne107};

    pub(crate) fn sample() -> Sample {
        Sample {
            sensor_id: ElementId::new("tt-101"),
            tag: "TT-101".into(),
            seq: 12,
            at: jiff::Timestamp::from_second(1_767_225_601).unwrap_or_default(),
            value: 65.25,
            ucum: "Cel",
            status: Ne107::Ok,
        }
    }

    #[test]
    fn json_and_csv_carry_the_same_fields() {
        let s = sample();
        assert_eq!(
            json(&s),
            "{\"tag\":\"TT-101\",\"value\":65.25,\"unit\":\"Cel\",\"quality\":\"good\",\"ne107\":\"OK\",\"ts\":\"2026-01-01T00:00:01Z\",\"seq\":12}"
        );
        assert_eq!(csv(&s), "2026-01-01T00:00:01Z,TT-101,65.25,Cel,good,OK,12");
        let odd = Sample {
            tag: "a\"b,c".into(),
            value: f64::NAN,
            ..s
        };
        assert!(json(&odd).contains("\"a\\\"b,c\"") && json(&odd).contains("\"value\":null"));
        assert!(csv(&odd).contains(",\"a\"\"b,c\",,"));
    }
}
