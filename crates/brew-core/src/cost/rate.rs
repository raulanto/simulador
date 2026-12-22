//! Una tarifa: un número o una fórmula de la fase D (ADR 0010). En el archivo es un número o un
//! texto; el texto se evalúa con la planta como está.

use serde::{Deserialize, Serialize};

use crate::formula::{Evaluator, parse};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Rate {
    Value(f64),
    Formula(String),
}

impl Default for Rate {
    fn default() -> Self {
        Self::Value(0.0)
    }
}

impl From<f64> for Rate {
    fn from(v: f64) -> Self {
        Self::Value(v)
    }
}

impl Rate {
    /// Lo que se escribió: el número con punto o la fórmula con «=».
    pub fn text(&self) -> String {
        match self {
            Self::Value(v) => crate::formula::plain(*v),
            Self::Formula(f) => {
                if f.trim_start().starts_with('=') {
                    f.clone()
                } else {
                    format!("={f}")
                }
            }
        }
    }

    /// Lee lo escrito en un campo: número (coma o punto decimal) o fórmula.
    pub fn read(text: &str) -> Result<Self, String> {
        let t = text.trim();
        if t.is_empty() {
            return Ok(Self::Value(0.0));
        }
        if let Some(n) = crate::formula::parse_number(t) {
            return Ok(Self::Value(n));
        }
        let src = t.strip_prefix('=').unwrap_or(t);
        parse(src).map_err(|e| e.to_string())?;
        Ok(Self::Formula(format!("={src}")))
    }

    /// El valor, o por qué no se pudo calcular.
    pub fn eval(&self, ev: &mut Evaluator) -> Result<f64, String> {
        match self {
            Self::Value(v) if v.is_finite() => Ok(*v),
            Self::Value(_) => Err("no es un número".into()),
            Self::Formula(src) => {
                let v = ev.formula(src, None);
                v.as_num().map_err(|e| e.to_string())
            }
        }
    }

    pub fn is_zero(&self) -> bool {
        matches!(self, Self::Value(v) if *v == 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Rate;

    #[test]
    fn reads_numbers_and_formulas() {
        assert_eq!(Rate::read("2,5"), Ok(Rate::Value(2.5)));
        assert_eq!(Rate::read(""), Ok(Rate::Value(0.0)));
        assert_eq!(Rate::read("=1+1"), Ok(Rate::Formula("=1+1".into())));
        assert_eq!(
            Rate::read("TARIFA(\"energia\")*2").map(|r| r.text()),
            Ok("=TARIFA(\"energia\")*2".into())
        );
        assert!(Rate::read("=1+").is_err());
        let json = serde_json::to_string(&[Rate::Value(3.0), Rate::Formula("=2".into())])
            .unwrap_or_default();
        assert_eq!(json, "[3.0,\"=2\"]");
    }
}
