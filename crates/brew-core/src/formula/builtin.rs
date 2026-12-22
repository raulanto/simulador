//! Funciones de matemáticas, estadística y lógica (las que no leen la planta). `IF` y `IFERROR`
//! se evalúan en `eval.rs` porque solo calculan la rama que toca.

use super::error::{ErrorKind, FormulaError};
use super::value::Value;

type Out = Result<Value, FormulaError>;

/// El mensaje empieza con «pide»: el evaluador le antepone el nombre en español.
pub(super) fn arity(args: &[Value], min: usize, max: usize) -> Result<(), FormulaError> {
    count(args.len(), min, max)
}

pub(super) fn count(n: usize, min: usize, max: usize) -> Result<(), FormulaError> {
    if n < min || n > max {
        let want = match (min, max) {
            (a, b) if a == b => format!("{a}"),
            (a, usize::MAX) => format!("al menos {a}"),
            (a, b) => format!("de {a} a {b}"),
        };
        return Err(FormulaError::new(
            ErrorKind::Value,
            format!("pide {want} argumentos y recibió {n}"),
        ));
    }
    Ok(())
}

/// Números de los argumentos: de un rango toma solo los números; un argumento directo debe
/// poder leerse como número. Un error en cualquiera se devuelve.
pub(super) fn numbers(args: &[Value]) -> Result<Vec<f64>, FormulaError> {
    let mut out = Vec::new();
    for a in args {
        match a {
            Value::List(l) => {
                for v in l {
                    match v {
                        Value::Num(x) => out.push(*x),
                        Value::Error(e) => return Err(e.clone()),
                        _ => {}
                    }
                }
            }
            Value::Empty => {}
            other => out.push(other.as_num()?),
        }
    }
    Ok(out)
}

fn bools(args: &[Value]) -> Result<Vec<bool>, FormulaError> {
    let mut out = Vec::new();
    for a in args {
        match a {
            Value::List(l) => {
                for v in l {
                    match v {
                        Value::Num(_) | Value::Bool(_) => out.push(v.as_bool()?),
                        Value::Error(e) => return Err(e.clone()),
                        _ => {}
                    }
                }
            }
            other => out.push(other.as_bool()?),
        }
    }
    Ok(out)
}

fn one(args: &[Value]) -> Result<f64, FormulaError> {
    arity(args, 1, 1)?;
    args[0].as_num()
}

fn num_err(msg: &str) -> FormulaError {
    FormulaError::new(ErrorKind::Num, msg)
}

fn div0(msg: &str) -> FormulaError {
    FormulaError::new(ErrorKind::Div0, msg)
}

fn mean(x: &[f64]) -> Result<f64, FormulaError> {
    if x.is_empty() {
        return Err(div0("no hay números que promediar"));
    }
    Ok(x.iter().sum::<f64>() / x.len() as f64)
}

fn variance(x: &[f64]) -> Result<f64, FormulaError> {
    if x.len() < 2 {
        return Err(div0("hacen falta al menos dos números"));
    }
    let m = mean(x)?;
    Ok(x.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (x.len() - 1) as f64)
}

fn sorted(mut x: Vec<f64>) -> Vec<f64> {
    x.sort_by(f64::total_cmp);
    x
}

/// Percentil inclusivo con interpolación lineal; `k` de 0 a 1.
pub fn percentile(x: &[f64], k: f64) -> Result<f64, FormulaError> {
    if x.is_empty() {
        return Err(num_err("no hay números"));
    }
    if !(0.0..=1.0).contains(&k) {
        return Err(num_err("k va de 0 a 1"));
    }
    let s = sorted(x.to_vec());
    let rank = k * (s.len() - 1) as f64;
    let (lo, hi) = (rank.floor() as usize, rank.ceil() as usize);
    Ok(s[lo] + (s[hi] - s[lo]) * (rank - lo as f64))
}

const NAMES: [&str; 23] = [
    "SUM",
    "AVERAGE",
    "MIN",
    "MAX",
    "COUNT",
    "ROUND",
    "ABS",
    "SQRT",
    "POWER",
    "LN",
    "LOG",
    "EXP",
    "PI",
    "MOD",
    "INT",
    "SIGN",
    "STDEV",
    "VAR",
    "MEDIAN",
    "PERCENTILE",
    "AND",
    "OR",
    "NOT",
];

/// `None` si `name` (canónico) no es de este módulo.
pub(super) fn call(name: &str, args: &[Value]) -> Option<Out> {
    NAMES.contains(&name).then(|| eval(name, args))
}

fn eval(name: &str, args: &[Value]) -> Out {
    let v = match name {
        "SUM" => numbers(args)?.iter().sum(),
        "AVERAGE" => mean(&numbers(args)?)?,
        "MIN" => numbers(args)?.into_iter().reduce(f64::min).unwrap_or(0.0),
        "MAX" => numbers(args)?.into_iter().reduce(f64::max).unwrap_or(0.0),
        "COUNT" => args
            .iter()
            .map(|a| match a {
                Value::List(l) => l.iter().filter(|v| matches!(v, Value::Num(_))).count(),
                Value::Empty | Value::Error(_) => 0,
                other => usize::from(other.as_num().is_ok()),
            })
            .sum::<usize>() as f64,
        "ROUND" => {
            arity(args, 1, 2)?;
            let d = args.get(1).map_or(Ok(0.0), Value::as_num)?.trunc();
            let f = 10f64.powi(d as i32);
            (args[0].as_num()? * f).round() / f
        }
        "ABS" => one(args)?.abs(),
        "SQRT" => match one(args)? {
            x if x < 0.0 => return Err(num_err("raíz de un número negativo")),
            x => x.sqrt(),
        },
        "POWER" => {
            arity(args, 2, 2)?;
            args[0].as_num()?.powf(args[1].as_num()?)
        }
        "LN" => match one(args)? {
            x if x <= 0.0 => return Err(num_err("logaritmo de un número no positivo")),
            x => x.ln(),
        },
        "LOG" => {
            arity(args, 1, 2)?;
            let x = args[0].as_num()?;
            let b = args.get(1).map_or(Ok(10.0), Value::as_num)?;
            if x <= 0.0 || b <= 0.0 || b == 1.0 {
                return Err(num_err("logaritmo fuera de dominio"));
            }
            x.log(b)
        }
        "EXP" => one(args)?.exp(),
        "PI" => {
            arity(args, 0, 0)?;
            std::f64::consts::PI
        }
        "MOD" => {
            arity(args, 2, 2)?;
            let (a, b) = (args[0].as_num()?, args[1].as_num()?);
            if b == 0.0 {
                return Err(div0("residuo entre cero"));
            }
            a - b * (a / b).floor()
        }
        "INT" => one(args)?.floor(),
        "SIGN" => match one(args)? {
            0.0 => 0.0,
            x => x.signum(),
        },
        "STDEV" => variance(&numbers(args)?)?.sqrt(),
        "VAR" => variance(&numbers(args)?)?,
        "MEDIAN" => percentile(&numbers(args)?, 0.5)?,
        "PERCENTILE" => {
            arity(args, 2, 2)?;
            percentile(&numbers(&args[..1])?, args[1].as_num()?)?
        }
        "AND" => return Ok(Value::Bool(bools(args)?.into_iter().all(|b| b))),
        "OR" => return Ok(Value::Bool(bools(args)?.into_iter().any(|b| b))),
        "NOT" => {
            arity(args, 1, 1)?;
            return Ok(Value::Bool(!args[0].as_bool()?));
        }
        _ => {
            return Err(FormulaError::new(
                ErrorKind::Name,
                format!("{name} se evalúa aparte"),
            ));
        }
    };
    Ok(Value::num(v))
}
