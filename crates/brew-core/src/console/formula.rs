//! «formula =EXPRESIÓN» (o una línea que empieza con «=») evalúa con la planta como está, y
//! «variable NOMBRE» muestra una variable del proyecto con su valor y quién la usa.

use super::{ConsoleError, Request};
use crate::Project;
use crate::formula::{Value, usage};
use crate::plant::Plant;

/// La expresión si la línea es una fórmula; el resto de la línea va tal cual (con espacios).
pub(super) fn parse_line(line: &str) -> Option<Result<Request, ConsoleError>> {
    let t = line.trim();
    if t.starts_with('=') {
        return Some(Ok(Request::Formula(t.to_string())));
    }
    let (verb, rest) = t.split_once(char::is_whitespace).unwrap_or((t, ""));
    match verb.to_lowercase().as_str() {
        "formula" | "fórmula" if rest.trim().is_empty() => Some(Err(ConsoleError::Missing(
            "la fórmula, por ejemplo =PROMEDIO(1;2)",
        ))),
        "formula" | "fórmula" => Some(Ok(Request::Formula(rest.trim().to_string()))),
        _ => None,
    }
}

pub(super) fn parse_variable(rest: &[&str], project: &Project) -> Result<Request, ConsoleError> {
    match rest {
        [] => Ok(Request::Variable(None)),
        [name] => project
            .formulas
            .variable(name)
            .map(|f| Request::Variable(Some(f.name.clone())))
            .ok_or_else(|| ConsoleError::Invalid((*name).into())),
        [_, other, ..] => Err(ConsoleError::Invalid((*other).into())),
    }
}

fn shown(v: &Value, unit: &str) -> String {
    match v {
        Value::Error(e) => e.to_string(),
        Value::Num(_) if !unit.is_empty() => format!("{} {unit}", v.display()),
        other => other.display(),
    }
}

/// El valor de una fórmula, o su error con el motivo.
pub fn formula_answer(plant: &Plant, expr: &str) -> String {
    format!("{} → {}", expr.trim(), shown(&plant.evaluate(expr), ""))
}

/// Una variable (o la lista de todas) con su fórmula, valor y usos.
pub fn variable_answer(plant: &Plant, name: Option<&str>) -> Vec<String> {
    let all = &plant.project.formulas.variables;
    let Some(name) = name else {
        if all.is_empty() {
            return vec!["No hay variables; agrégalas en la pestaña «Fórmulas»".into()];
        }
        return all
            .iter()
            .map(|f| format!("{} = {}", f.name, shown(&plant.evaluate(&f.name), &f.unit)))
            .collect();
    };
    let Some(f) = plant.project.formulas.variable(name) else {
        return vec![format!("no hay la variable «{name}»")];
    };
    let mut out = vec![
        format!("{} = {}", f.name, shown(&plant.evaluate(&f.name), &f.unit)),
        format!("Fórmula: {}", f.expr),
    ];
    if !f.description.is_empty() {
        out.push(f.description.clone());
    }
    let users = usage(&plant.project, &f.name);
    out.push(if users.is_empty() {
        "Nadie la usa".into()
    } else {
        format!("La usan: {}", users.join(", "))
    });
    out
}
