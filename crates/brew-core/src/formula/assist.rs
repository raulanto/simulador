//! Ayuda al escribir una fórmula: qué completar en el cursor (funciones, variables, tags,
//! KPI, parámetros, hojas) y en qué argumento de qué función está.

use std::ops::Range;

use super::docs::{FunctionDoc, fold, function, starting_with};
use super::lex::{Tok, scan};
use crate::project::Project;

#[derive(Debug, Clone, PartialEq)]
pub struct Suggestion {
    /// Lo que se ve en la lista.
    pub label: String,
    /// Lo que reemplaza a `range` del texto.
    pub insert: String,
    pub detail: String,
    pub range: Range<usize>,
}

const KPIS: [&str; 6] = [
    "rendimiento",
    "eficiencia",
    "energia",
    "litros",
    "esperados",
    "alertas",
];
const PARAMS: [&str; 7] = [
    "ambiente",
    "paso",
    "semilla",
    "velocidad",
    "tiempo",
    "etapa",
    "tiempo_etapa",
];

/// La función abierta más interna antes de `cursor` y en qué argumento va (desde 0).
pub fn call_at(src: &str, cursor: usize) -> Option<(&'static FunctionDoc, usize)> {
    let toks: Vec<_> = scan(src).into_iter().filter(|t| t.end <= cursor).collect();
    let mut stack: Vec<(Option<&'static FunctionDoc>, usize)> = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        match &t.tok {
            Tok::LParen => {
                let f = match i.checked_sub(1).map(|j| &toks[j].tok) {
                    Some(Tok::Ident(name)) => function(name),
                    _ => None,
                };
                stack.push((f, 0));
            }
            Tok::RParen => {
                stack.pop();
            }
            Tok::Sep => {
                if let Some(top) = stack.last_mut() {
                    top.1 += 1;
                }
            }
            _ => {}
        }
    }
    stack
        .into_iter()
        .rev()
        .find_map(|(f, arg)| f.map(|f| (f, arg)))
}

/// La palabra que se está escribiendo justo antes del cursor.
fn word_before(src: &str, cursor: usize) -> Range<usize> {
    let head = &src[..cursor.min(src.len())];
    let start = head
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_alphanumeric() || matches!(c, '_' | '.'))
        .last()
        .map_or(head.len(), |(i, _)| i);
    start..head.len()
}

/// Si el cursor está dentro de un texto entre comillas sin cerrar: desde después de la
/// comilla hasta el cursor.
fn open_text(src: &str, cursor: usize) -> Option<Range<usize>> {
    let head = &src[..cursor.min(src.len())];
    let quotes: Vec<usize> = head.match_indices('"').map(|(i, _)| i).collect();
    (quotes.len() % 2 == 1).then(|| quotes[quotes.len() - 1] + 1..head.len())
}

fn hits<'a>(
    names: impl IntoIterator<Item = (String, String)> + 'a,
    typed: &'a str,
) -> impl Iterator<Item = (String, String)> + 'a {
    let t = fold(typed);
    names
        .into_iter()
        .filter(move |(n, _)| fold(n).starts_with(&t) && fold(n) != t)
}

/// Qué ofrecer en el cursor, hasta 12.
pub fn suggestions(p: &Project, src: &str, cursor: usize) -> Vec<Suggestion> {
    let cursor = cursor.min(src.len());
    let mut out = Vec::new();
    if let Some(range) = open_text(src, cursor) {
        // Dentro de comillas: el primer argumento de una función de la planta.
        let typed = &src[range.clone()];
        let options: Vec<(String, String)> = match call_at(src, cursor) {
            Some((f, 0)) => match f.name {
                "TAG" => p
                    .sensors
                    .iter()
                    .map(|s| {
                        (
                            s.tag.clone(),
                            format!("{} ({})", s.kind.label(), s.unit.symbol()),
                        )
                    })
                    .collect(),
                "KPI" => KPIS
                    .iter()
                    .map(|k| (k.to_string(), "KPI del lote".into()))
                    .collect(),
                "PARAM" => PARAMS
                    .iter()
                    .map(|k| (k.to_string(), "parámetro".into()))
                    .collect(),
                "STOCK" => p
                    .inventory
                    .materials
                    .iter()
                    .map(|m| (m.code.clone(), m.name.clone()))
                    .collect(),
                "REPLICAS" => p
                    .experiments
                    .list
                    .iter()
                    .map(|e| (e.name.clone(), "experimento".into()))
                    .collect(),
                "ELECTRIC_LOAD" => p
                    .electrical
                    .circuits
                    .iter()
                    .map(|c| (c.tag.clone(), "circuito".into()))
                    .collect(),
                _ => Vec::new(),
            },
            Some((f, 1)) if f.name == "TAG" => ["actual", "promedio", "min", "max"]
                .iter()
                .map(|m| (m.to_string(), "de la corrida".into()))
                .collect(),
            _ => Vec::new(),
        };
        out.extend(hits(options, typed).map(|(n, d)| Suggestion {
            label: n.clone(),
            insert: format!("{n}\""),
            detail: d,
            range: range.clone(),
        }));
        out.truncate(12);
        return out;
    }
    let range = word_before(src, cursor);
    let typed = &src[range.clone()];
    if typed.is_empty() || typed.starts_with(|c: char| c.is_ascii_digit()) {
        return out;
    }
    out.extend(starting_with(typed).map(|f| Suggestion {
        label: format!("{}({})", f.es, f.args),
        insert: format!("{}(", f.es),
        detail: f.help.to_string(),
        range: range.clone(),
    }));
    let vars = p
        .formulas
        .variables
        .iter()
        .map(|v| (v.name.clone(), format!("variable · {}", v.expr)));
    let sheets = p
        .formulas
        .sheets
        .iter()
        .map(|s| (super::refs::sheet_text(&s.name), "hoja".to_string()));
    out.extend(hits(vars.chain(sheets), typed).map(|(n, d)| Suggestion {
        insert: if d == "hoja" {
            format!("{n}!")
        } else {
            n.clone()
        },
        label: n,
        detail: d,
        range: range.clone(),
    }));
    out.truncate(12);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_call_and_argument_at_the_cursor() {
        let src = "=SI(TAG(\"TT-1\"; ";
        let (f, arg) = call_at(src, src.len()).expect("dentro de TAG");
        assert_eq!((f.name, arg), ("TAG", 1));
        let src = "=SI(TAG(\"TT-1\"); ";
        assert_eq!(
            call_at(src, src.len()).map(|(f, a)| (f.name, a)),
            Some(("IF", 1))
        );
        assert!(call_at("=1+2", 4).is_none());
    }

    #[test]
    fn suggests_functions_variables_and_tags() {
        let mut p = crate::test_support::project();
        p.formulas.variables.push(crate::formula::Formula::new(
            crate::ElementId::new("v-1"),
            "promedio_macerado",
            "=1",
        ));
        let s = suggestions(&p, "=PROM", 5);
        assert!(s.iter().any(|x| x.insert == "PROMEDIO("), "{s:?}");
        assert!(s.iter().any(|x| x.insert == "promedio_macerado"));
        assert!(s.iter().all(|x| x.range == (1..5)));
        let src = "=TAG(\"tt";
        let s = suggestions(&p, src, src.len());
        assert_eq!(s.first().map(|x| x.insert.as_str()), Some("TT-101\""));
        assert!(suggestions(&p, "=1+", 3).is_empty());
    }
}
