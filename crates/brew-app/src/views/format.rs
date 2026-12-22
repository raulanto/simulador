//! Cifras, tiempos y unidades como se muestran: coma decimal y punto de miles (es-ES, el mismo
//! `I18n` de la app), decimales según la magnitud, tiempos en s, min, h o d y porcentajes con %.
//! Lo usan Estadísticas, Experimentos e Historial.

use ely_gpui_component::i18n::Locale;

fn es(v: f64, decimals: usize) -> String {
    Locale::of("es-ES").number(v, decimals)
}

/// Decimales según la magnitud: 1 234 · 123,4 · 12,3 · 1,23 · 0,123 · 0,0012.
pub fn number(v: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let a = v.abs();
    let decimals = if a == 0.0 || (v.fract() == 0.0 && a < 1e15) || a >= 1000.0 {
        0
    } else if a >= 10.0 {
        1
    } else if a >= 1.0 {
        2
    } else if a >= 0.01 {
        3
    } else {
        // Dos cifras significativas para lo muy chico, sin notación científica.
        ((-a.log10()).ceil() as usize + 1).min(9)
    };
    let text = es(v, decimals);
    if text
        .trim_start_matches('−')
        .chars()
        .all(|c| c == '0' || c == ',')
    {
        "0".into()
    } else {
        text
    }
}

/// «45 s», «2,5 s», «12 min 5 s», «1 h 12 min», «2 d 3 h».
pub fn duration(s: f64) -> String {
    if !s.is_finite() {
        return "—".into();
    }
    if s < 0.0 {
        return format!("−{}", duration(-s));
    }
    if s < 10.0 {
        return format!("{} s", number((s * 100.0).round() / 100.0));
    }
    if s < 59.5 {
        return format!("{:.0} s", s);
    }
    let pair = |a: u64, ua: &str, b: u64, ub: &str| {
        if b == 0 {
            format!("{a} {ua}")
        } else {
            format!("{a} {ua} {b} {ub}")
        }
    };
    let t = s.round() as u64;
    if t < 3600 {
        return pair(t / 60, "min", t % 60, "s");
    }
    let m = (s / 60.0).round() as u64;
    if m < 24 * 60 {
        return pair(m / 60, "h", m % 60, "min");
    }
    let h = (s / 3600.0).round() as u64;
    pair(h / 24, "d", h % 24, "h")
}

/// Reloj de un eje de tiempo: «1:05:00» o «5:00».
pub fn clock(s: f64) -> String {
    let s = s.max(0.0).round() as i64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// Fecha y hora locales de una marca en ms UTC: «22/12/2026 17:05».
pub fn moment(ms: f64) -> String {
    jiff::Timestamp::from_millisecond(ms as i64)
        .map(|t| {
            t.to_zoned(jiff::tz::TimeZone::system())
                .strftime("%d/%m/%Y %H:%M")
                .to_string()
        })
        .unwrap_or_default()
}

/// «45,2 %»; los enteros sin decimales.
pub fn percent(v: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let d = if (v * 10.0).round() % 10.0 == 0.0 {
        0
    } else {
        1
    };
    format!("{} %", es(v, d))
}

/// Un valor con su unidad del reporte: s como tiempo legible, % como porcentaje, 1/h por hora.
pub fn value(v: f64, unit: &str) -> String {
    match unit {
        "s" => duration(v),
        "%" => percent(v),
        "1/h" => format!("{} por hora", number(v)),
        "" => number(v),
        u => format!("{} {u}", number(v)),
    }
}

/// Corta un nombre largo con «…» para el borde de una gráfica.
pub fn short(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut s: String = text.chars().take(max.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_use_spanish_separators_and_digits_by_size() {
        assert_eq!(number(0.0), "0");
        assert_eq!(number(12345.678901), "12.346");
        assert_eq!(number(123.45), "123,5");
        assert_eq!(number(3.256), "3,26");
        assert_eq!(number(0.5), "0,500");
        assert_eq!(number(0.0000123), "0,000012");
        assert_eq!(number(7.0), "7");
        assert_eq!(number(-2.5), "−2,50");
        assert_eq!(number(f64::NAN), "—");
    }

    #[test]
    fn durations_read_as_people_say_them() {
        assert_eq!(duration(45.0), "45 s");
        assert_eq!(duration(2.5), "2,50 s");
        assert_eq!(duration(725.0), "12 min 5 s");
        assert_eq!(duration(720.0), "12 min");
        assert_eq!(duration(4320.0), "1 h 12 min");
        assert_eq!(duration(7200.0), "2 h");
        assert_eq!(duration(183_600.0), "2 d 3 h");
        assert_eq!(duration(59.7), "1 min");
        assert_eq!(clock(3900.0), "1:05:00");
    }

    #[test]
    fn units_and_percent() {
        assert_eq!(percent(45.24), "45,2 %");
        assert_eq!(percent(100.0), "100 %");
        assert_eq!(value(3.5, "1/h"), "3,50 por hora");
        assert_eq!(value(90.0, "s"), "1 min 30 s");
        assert_eq!(value(12.0, "kg"), "12 kg");
        assert_eq!(short("FV-201 Fermentador cónico", 10), "FV-201 Fe…");
    }
}
