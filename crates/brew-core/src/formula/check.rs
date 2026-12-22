//! Validación de una variable: nombre, sintaxis, funciones y variables que existan, y que no
//! se llame a sí misma por otro camino.

use super::docs::function;
use super::parse::{Expr, parse};
use super::refs::parse_cell;
use super::sheet::{Formula, Formulas};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Name,
    Expr,
}

/// Nombres de variables que usa una fórmula, sin repetir y en orden.
pub fn names_in(src: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Ok(e) = parse(src) {
        e.walk(&mut |x| {
            if let Expr::Name(n) = x
                && !out.iter().any(|o| o.eq_ignore_ascii_case(n))
            {
                out.push(n.clone());
            }
        });
    }
    out
}

/// Si la fórmula nombra a `name` (sin importar mayúsculas).
pub fn mentions(src: &str, name: &str) -> bool {
    names_in(src)
        .iter()
        .any(|n| n.to_lowercase() == name.to_lowercase())
}

fn name_problem(all: &Formulas, f: &Formula) -> Option<String> {
    let n = f.name.trim();
    if n.is_empty() {
        return Some("ponle un nombre".into());
    }
    let mut chars = n.chars();
    if !chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
        || !n.chars().all(|c| c.is_alphanumeric() || c == '_')
    {
        return Some("solo letras, números y «_», empezando con letra".into());
    }
    if parse_cell(n).is_some() {
        return Some(format!("«{n}» se confunde con una celda"));
    }
    if function(n).is_some() {
        return Some(format!("«{n}» es el nombre de una función"));
    }
    if matches!(
        n.to_uppercase().as_str(),
        "VERDADERO" | "FALSO" | "TRUE" | "FALSE"
    ) {
        return Some("es una palabra reservada".into());
    }
    all.variables
        .iter()
        .any(|o| o.id != f.id && o.name.to_lowercase() == n.to_lowercase())
        .then(|| format!("ya hay una variable «{n}»"))
}

/// Camino de vuelta a `start` siguiendo variables, si la fórmula de `start` es `src`.
fn cycle(all: &Formulas, start: &str, src: &str) -> Option<Vec<String>> {
    fn go(
        all: &Formulas,
        start: &str,
        src: &str,
        path: &mut Vec<String>,
        seen: &mut Vec<String>,
    ) -> bool {
        for n in names_in(src) {
            let low = n.to_lowercase();
            if low == start {
                path.push(n);
                return true;
            }
            if seen.contains(&low) {
                continue;
            }
            seen.push(low);
            if let Some(v) = all.variable(&n) {
                path.push(v.name.clone());
                if go(all, start, &v.expr, path, seen) {
                    return true;
                }
                path.pop();
            }
        }
        false
    }
    let mut path = vec![start.to_string()];
    go(all, &start.to_lowercase(), src, &mut path, &mut Vec::new()).then_some(path)
}

/// Problemas de una variable antes de guardarla, por campo.
pub fn problems(all: &Formulas, f: &Formula) -> Vec<(Field, String)> {
    let mut out = Vec::new();
    if let Some(p) = name_problem(all, f) {
        out.push((Field::Name, p));
    }
    let e = match parse(&f.expr) {
        Ok(e) => e,
        Err(e) => {
            out.push((Field::Expr, e.to_string()));
            return out;
        }
    };
    e.walk(&mut |x| match x {
        Expr::Call(name, _) if function(name).is_none() => {
            out.push((Field::Expr, format!("no existe la función «{name}»")));
        }
        Expr::Name(n) if n.to_lowercase() != f.name.to_lowercase() && all.variable(n).is_none() => {
            out.push((Field::Expr, format!("no existe la variable «{n}»")));
        }
        Expr::Cell(c) | Expr::Range(c, _) if c.sheet.is_none() => out.push((
            Field::Expr,
            "una variable nombra la hoja de sus celdas: Hoja1!A1".into(),
        )),
        Expr::Cell(c) | Expr::Range(c, _) => {
            if let Some(s) = &c.sheet
                && all.sheet(s).is_none()
            {
                out.push((Field::Expr, format!("no existe la hoja «{s}»")));
            }
        }
        _ => {}
    });
    if !f.name.trim().is_empty()
        && let Some(path) = cycle(all, f.name.trim(), &f.expr)
    {
        out.push((
            Field::Expr,
            format!("referencia circular: {}", path.join(" → ")),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::ElementId;

    fn var(id: &str, name: &str, expr: &str) -> Formula {
        Formula::new(ElementId::new(id), name, expr)
    }

    #[test]
    fn names_unknowns_and_cycles_are_reported() {
        let mut all = Formulas::default();
        all.variables.push(var("f-1", "a", "=b+1"));
        all.variables.push(var("f-2", "b", "=c*2"));
        let c = var("f-3", "c", "=a");
        let p = problems(&all, &c);
        assert!(
            p.iter()
                .any(|(_, m)| m == "referencia circular: c → a → b → c"),
            "{p:?}"
        );
        let ok = var("f-3", "c", "=SUMA(1;2)");
        assert!(problems(&all, &ok).is_empty());
        for (name, why) in [
            ("A1", "celda"),
            ("suma", "función"),
            ("1x", "letra"),
            ("b", "ya hay"),
        ] {
            let p = problems(&all, &var("f-9", name, "=1"));
            assert!(
                p.iter().any(|(f, m)| *f == Field::Name && m.contains(why)),
                "{name}: {p:?}"
            );
        }
        let p = problems(&all, &var("f-9", "d", "=FOO(1)+zzz+A1"));
        assert_eq!(p.len(), 3, "{p:?}");
        assert!(matches!(
            problems(&all, &var("f-9", "d", "=1+")).as_slice(),
            [(Field::Expr, _)]
        ));
        assert_eq!(names_in("=a+B+a*SUMA(x)"), ["a", "B", "x"]);
    }
}
