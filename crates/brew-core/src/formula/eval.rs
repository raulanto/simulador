//! Evaluador: recorre el árbol pidiendo al entorno las variables, las celdas y las funciones
//! de la planta. Recuerda lo ya calculado en la pasada (recálculo por dependencias: cada
//! variable o celda se calcula una vez, cuando alguien la pide) y detecta las referencias
//! circulares por la pila de lo que se está calculando.

use std::collections::HashMap;

use super::docs::{fold, function};
use super::error::{ErrorKind, FormulaError};
use super::parse::{BinOp, Expr, parse};
use super::refs::cell_name;
use super::value::{Value, literal};
use super::{builtin, engineering};

/// Lo que la fórmula puede leer.
pub trait Env {
    /// Texto de la fórmula de una variable del proyecto (sin importar mayúsculas).
    fn variable(&self, name: &str) -> Option<String>;
    /// Contenido de una celda: `None` si la celda está vacía.
    fn cell(&self, sheet: &str, col: u32, row: u32) -> Option<String>;
    fn has_sheet(&self, sheet: &str) -> bool;
    /// Funciones de la planta por su nombre canónico (TAG, KPI…); `None` si no la conoce.
    fn system(&self, name: &str, args: &[Value]) -> Option<Value>;
}

/// Un entorno sin nada: solo números, funciones y operadores.
pub struct NoEnv;

impl Env for NoEnv {
    fn variable(&self, _: &str) -> Option<String> {
        None
    }
    fn cell(&self, _: &str, _: u32, _: u32) -> Option<String> {
        None
    }
    fn has_sheet(&self, _: &str) -> bool {
        false
    }
    fn system(&self, _: &str, _: &[Value]) -> Option<Value> {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Key {
    Var(String),
    Cell(String, u32, u32),
}

impl Key {
    fn text(&self) -> String {
        match self {
            Self::Var(n) => n.clone(),
            Self::Cell(s, c, r) => format!("{s}!{}", cell_name(*c, *r)),
        }
    }
}

/// Más hondo que esto se toma como error, para no agotar la pila.
const MAX_DEPTH: usize = 200;
/// Celdas de un rango.
const MAX_RANGE: u64 = 100_000;

pub struct Evaluator<'a> {
    env: &'a dyn Env,
    memo: HashMap<Key, Value>,
    busy: Vec<Key>,
    sheet: Option<String>,
}

impl<'a> Evaluator<'a> {
    pub fn new(env: &'a dyn Env) -> Self {
        Self {
            env,
            memo: HashMap::new(),
            busy: Vec::new(),
            sheet: None,
        }
    }

    /// Evalúa un texto; `sheet` es la hoja de las referencias que no nombran hoja.
    pub fn formula(&mut self, src: &str, sheet: Option<&str>) -> Value {
        match parse(src) {
            Ok(e) => {
                let before = std::mem::replace(&mut self.sheet, sheet.map(str::to_string));
                let v = self.eval(&e);
                self.sheet = before;
                v
            }
            Err(e) => Value::Error(e),
        }
    }

    pub fn variable(&mut self, name: &str) -> Value {
        let key = Key::Var(name.to_lowercase());
        self.memoized(key, |ev| match ev.env.variable(name) {
            Some(src) => ev.formula(&src, None),
            None => Value::err(ErrorKind::Name, format!("no existe la variable «{name}»")),
        })
    }

    pub fn cell(&mut self, sheet: &str, col: u32, row: u32) -> Value {
        if !self.env.has_sheet(sheet) {
            return Value::err(ErrorKind::Ref, format!("no existe la hoja «{sheet}»"));
        }
        let key = Key::Cell(sheet.to_string(), col, row);
        self.memoized(key, |ev| match ev.env.cell(sheet, col, row) {
            Some(raw) if raw.trim_start().starts_with('=') => ev.formula(&raw, Some(sheet)),
            Some(raw) => literal(&raw),
            None => Value::Empty,
        })
    }

    fn memoized(&mut self, key: Key, f: impl FnOnce(&mut Self) -> Value) -> Value {
        if let Some(v) = self.memo.get(&key) {
            return v.clone();
        }
        if let Some(i) = self.busy.iter().position(|k| k == &key) {
            let path: Vec<String> = self.busy[i..].iter().chain([&key]).map(Key::text).collect();
            return Value::err(
                ErrorKind::Cycle,
                format!("referencia circular: {}", path.join(" → ")),
            );
        }
        if self.busy.len() >= MAX_DEPTH {
            return Value::err(
                ErrorKind::Ref,
                format!("cadena de referencias de más de {MAX_DEPTH} pasos"),
            );
        }
        self.busy.push(key.clone());
        let v = f(self);
        self.busy.pop();
        self.memo.insert(key, v.clone());
        v
    }

    fn sheet_of(&self, named: &Option<String>) -> Result<String, Value> {
        named.clone().or_else(|| self.sheet.clone()).ok_or_else(|| {
            Value::err(
                ErrorKind::Ref,
                "fuera de una hoja, la celda debe nombrar su hoja: Hoja1!A1",
            )
        })
    }

    pub fn eval(&mut self, e: &Expr) -> Value {
        match e {
            Expr::Num(v) => Value::num(*v),
            Expr::Text(t) => Value::Text(t.clone()),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Error(k) => Value::err(*k, k.meaning()),
            Expr::Cell(r) => match self.sheet_of(&r.sheet) {
                Ok(s) => self.cell(&s, r.col, r.row),
                Err(v) => v,
            },
            Expr::Range(a, b) => {
                let s = match self.sheet_of(&a.sheet) {
                    Ok(s) => s,
                    Err(v) => return v,
                };
                let (c0, c1) = (a.col.min(b.col), a.col.max(b.col));
                let (r0, r1) = (a.row.min(b.row), a.row.max(b.row));
                if u64::from(c1 - c0 + 1) * u64::from(r1 - r0 + 1) > MAX_RANGE {
                    return Value::err(ErrorKind::Num, "rango de más de 100 000 celdas");
                }
                let mut out = Vec::new();
                for row in r0..=r1 {
                    for col in c0..=c1 {
                        out.push(self.cell(&s, col, row));
                    }
                }
                Value::List(out)
            }
            Expr::Name(n) => self.variable(n),
            Expr::Neg(x) => match self.eval(x).as_num() {
                Ok(v) => Value::num(-v),
                Err(e) => Value::Error(e),
            },
            Expr::Percent(x) => match self.eval(x).as_num() {
                Ok(v) => Value::num(v / 100.0),
                Err(e) => Value::Error(e),
            },
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.eval(a), self.eval(b));
                binary(*op, &a, &b).unwrap_or_else(Value::Error)
            }
            Expr::Call(name, args) => self.call(name, args),
        }
    }

    fn call(&mut self, written: &str, args: &[Expr]) -> Value {
        let Some(doc) = function(written) else {
            return Value::err(
                ErrorKind::Name,
                format!("no existe la función «{}»", fold(written)),
            );
        };
        let name = doc.name;
        match name {
            "IF" | "IFERROR" => {
                let (min, max) = if name == "IF" { (2, 3) } else { (2, 2) };
                if let Err(e) = builtin::count(args.len(), min, max) {
                    return Value::err(e.kind, format!("{} {}", doc.es, e.message));
                }
            }
            _ => {}
        }
        match name {
            "IF" => {
                return match self.eval(&args[0]).as_bool() {
                    Ok(true) => self.eval(&args[1]),
                    Ok(false) => args.get(2).map_or(Value::Bool(false), |e| self.eval(e)),
                    Err(e) => Value::Error(e),
                };
            }
            "IFERROR" => {
                let v = self.eval(&args[0]);
                return if v.error().is_some() {
                    self.eval(&args[1])
                } else {
                    v
                };
            }
            _ => {}
        }
        let vals: Vec<Value> = args.iter().map(|a| self.eval(a)).collect();
        let r = builtin::call(name, &vals).or_else(|| engineering::call(name, &vals));
        match r {
            Some(Ok(v)) => v,
            Some(Err(mut e)) => {
                if e.message.starts_with("pide ") {
                    e.message = format!("{} {}", doc.es, e.message);
                }
                Value::Error(e)
            }
            None => {
                // Las de la planta: un error en un argumento se devuelve tal cual.
                if let Some(e) = vals.iter().find_map(Value::error) {
                    return Value::Error(e.clone());
                }
                self.env.system(name, &vals).unwrap_or_else(|| {
                    Value::err(
                        ErrorKind::NotAvailable,
                        format!("{} no tiene datos aquí", doc.es),
                    )
                })
            }
        }
    }
}

fn binary(op: BinOp, a: &Value, b: &Value) -> Result<Value, FormulaError> {
    if let Some(e) = a.error().or(b.error()) {
        return Err(e.clone());
    }
    let n = |op: fn(f64, f64) -> f64| -> Result<Value, FormulaError> {
        Ok(Value::num(op(a.as_num()?, b.as_num()?)))
    };
    match op {
        BinOp::Add => n(|x, y| x + y),
        BinOp::Sub => n(|x, y| x - y),
        BinOp::Mul => n(|x, y| x * y),
        BinOp::Div => {
            let y = b.as_num()?;
            if y == 0.0 {
                return Err(FormulaError::new(ErrorKind::Div0, "división entre cero"));
            }
            Ok(Value::num(a.as_num()? / y))
        }
        BinOp::Pow => n(f64::powf),
        BinOp::Concat => Ok(Value::Text(a.as_text()? + &b.as_text()?)),
        _ => {
            let ord = compare(a, b)?;
            use std::cmp::Ordering::*;
            Ok(Value::Bool(match op {
                BinOp::Eq => ord == Equal,
                BinOp::Ne => ord != Equal,
                BinOp::Lt => ord == Less,
                BinOp::Le => ord != Greater,
                BinOp::Gt => ord == Greater,
                _ => ord != Less,
            }))
        }
    }
}

/// Números con números; si alguno es texto, como texto sin importar mayúsculas.
fn compare(a: &Value, b: &Value) -> Result<std::cmp::Ordering, FormulaError> {
    let text = |v: &Value| matches!(v, Value::Text(_));
    if text(a) || text(b) {
        return Ok(a
            .as_text()?
            .to_lowercase()
            .cmp(&b.as_text()?.to_lowercase()));
    }
    Ok(a.as_num()?.total_cmp(&b.as_num()?))
}
