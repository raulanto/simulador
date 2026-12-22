//! Quién usa una variable: otras variables, celdas de las hojas, condiciones de etapa y de
//! pasos de secuencia, y variables de respuesta de experimentos.

use super::check::mentions;
use super::refs::cell_name;
use crate::project::Project;

/// Lugares que nombran a la variable `name`, en palabras.
pub fn usage(p: &Project, name: &str) -> Vec<String> {
    let f = &p.formulas;
    let mut out: Vec<String> = f
        .variables
        .iter()
        .filter(|v| v.name.to_lowercase() != name.to_lowercase() && mentions(&v.expr, name))
        .map(|v| format!("variable «{}»", v.name))
        .collect();
    for s in &f.sheets {
        out.extend(
            s.entries()
                .filter(|(_, _, raw)| raw.trim_start().starts_with('=') && mentions(raw, name))
                .map(|(c, r, _)| format!("hoja «{}» celda {}", s.name, cell_name(c, r))),
        );
    }
    out.extend(
        conditions(p)
            .into_iter()
            .filter_map(|(place, src)| mentions(&src, name).then_some(place)),
    );
    out
}

/// Cada fórmula escrita en una condición o una variable de respuesta, con dónde está.
pub fn conditions(p: &Project) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for rule in &p.stages {
        let stage = p.stage_text(rule.stage);
        for (when, list) in [("entrada", &rule.entry), ("salida", &rule.exit)] {
            out.extend(
                list.iter()
                    .filter_map(|c| c.formula())
                    .map(|src| (format!("etapa {stage} ({when})"), src.to_string())),
            );
        }
    }
    for s in &p.sequences {
        for (i, st) in s.steps.iter().enumerate() {
            out.extend(st.advance.iter().filter_map(|c| c.formula()).map(|src| {
                (
                    format!("secuencia «{}» paso {}", s.name, i + 1),
                    src.to_string(),
                )
            }));
        }
    }
    for e in &p.experiments.list {
        out.extend(
            e.responses
                .iter()
                .filter_map(|r| r.formula())
                .map(|src| (format!("experimento «{}»", e.name), src.to_string())),
        );
    }
    out
}
