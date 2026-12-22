//! Valores de una fórmula: número (en la unidad del SI de lo que mide), texto, booleano,
//! vacío, lista (un rango o réplicas) o error.

use super::error::{ErrorKind, FormulaError};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Num(f64),
    Text(String),
    Bool(bool),
    /// Celda vacía: cuenta como 0 en una cuenta y se salta en SUMA o PROMEDIO.
    Empty,
    List(Vec<Value>),
    Error(FormulaError),
}

impl Value {
    pub fn err(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self::Error(FormulaError::new(kind, message))
    }

    /// Un número; infinito o NaN es #NUM!.
    pub fn num(v: f64) -> Self {
        if v.is_finite() {
            Self::Num(v)
        } else {
            Self::err(ErrorKind::Num, "el resultado no es un número finito")
        }
    }

    pub fn error(&self) -> Option<&FormulaError> {
        match self {
            Self::Error(e) => Some(e),
            _ => None,
        }
    }

    pub fn as_num(&self) -> Result<f64, FormulaError> {
        match self {
            Self::Num(v) => Ok(*v),
            Self::Bool(b) => Ok(f64::from(u8::from(*b))),
            Self::Empty => Ok(0.0),
            Self::Text(t) => parse_number(t).ok_or_else(|| {
                FormulaError::new(ErrorKind::Value, format!("«{t}» no es un número"))
            }),
            Self::List(l) if l.len() == 1 => l[0].as_num(),
            Self::List(_) => Err(FormulaError::new(
                ErrorKind::Value,
                "un rango no es un número: usa SUMA, PROMEDIO u otra función",
            )),
            Self::Error(e) => Err(e.clone()),
        }
    }

    pub fn as_bool(&self) -> Result<bool, FormulaError> {
        match self {
            Self::Bool(b) => Ok(*b),
            Self::Text(t) => match t.to_uppercase().as_str() {
                "VERDADERO" | "TRUE" => Ok(true),
                "FALSO" | "FALSE" => Ok(false),
                _ => Err(FormulaError::new(
                    ErrorKind::Value,
                    format!("«{t}» no es VERDADERO ni FALSO"),
                )),
            },
            other => other.as_num().map(|v| v != 0.0),
        }
    }

    pub fn as_text(&self) -> Result<String, FormulaError> {
        match self {
            Self::Error(e) => Err(e.clone()),
            other => Ok(other.display()),
        }
    }

    /// Como se muestra en texto plano (la interfaz da formato a los números).
    pub fn display(&self) -> String {
        match self {
            Self::Num(v) => plain(*v),
            Self::Text(t) => t.clone(),
            Self::Bool(true) => "VERDADERO".into(),
            Self::Bool(false) => "FALSO".into(),
            Self::Empty => String::new(),
            Self::List(l) => format!("{{{} valores}}", l.len()),
            Self::Error(e) => e.kind.code().into(),
        }
    }
}

/// Número sin ceros de más, con coma decimal.
pub fn plain(v: f64) -> String {
    let s = format!("{:.9}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    let s = if s == "-0" { "0" } else { s };
    s.replace('.', ",")
}

/// «12,5», «12.5» o «-3e2».
pub fn parse_number(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let t = if t.contains('.') {
        t.to_string()
    } else {
        t.replacen(',', ".", 1)
    };
    t.parse().ok().filter(|v: &f64| v.is_finite())
}

/// El contenido de una celda que no es fórmula.
pub fn literal(raw: &str) -> Value {
    let t = raw.trim();
    if t.is_empty() {
        return Value::Empty;
    }
    if let Some(v) = parse_number(t) {
        return Value::Num(v);
    }
    match t.to_uppercase().as_str() {
        "VERDADERO" | "TRUE" => Value::Bool(true),
        "FALSO" | "FALSE" => Value::Bool(false),
        _ => Value::Text(raw.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literals_and_conversions() {
        assert_eq!(literal("12,5"), Value::Num(12.5));
        assert_eq!(literal(" 3e2 "), Value::Num(300.0));
        assert_eq!(literal("falso"), Value::Bool(false));
        assert_eq!(literal("Malta"), Value::Text("Malta".into()));
        assert_eq!(literal(""), Value::Empty);
        assert_eq!(Value::Text("2,5".into()).as_num().ok(), Some(2.5));
        assert!(Value::Text("dos".into()).as_num().is_err());
        assert_eq!(plain(0.1 + 0.2), "0,3");
        assert_eq!(plain(-0.0), "0");
        assert_eq!(plain(1250.0), "1250");
        assert!(Value::num(f64::INFINITY).error().is_some());
    }
}
