//! Leyenda del plano generada del proyecto: solo lo que se usa (letras de instrumento, formas
//! de burbuja, líneas de señal, servicios y materiales de tubería, clases de equipo y áreas).
//! Se exporta a CSV para pegarla en una hoja o en otro documento.

use std::collections::BTreeMap;

use super::numbering::split_tag;
use crate::catalog::isa_letters::read_tag;
use crate::project::Project;

#[derive(Debug, Clone, PartialEq)]
pub struct LegendRow {
    pub group: &'static str,
    /// Símbolo, código o abreviatura.
    pub symbol: String,
    pub meaning: String,
}

fn row(group: &'static str, symbol: impl Into<String>, meaning: impl Into<String>) -> LegendRow {
    LegendRow {
        group,
        symbol: symbol.into(),
        meaning: meaning.into(),
    }
}

pub fn legend(p: &Project) -> Vec<LegendRow> {
    let mut out = Vec::new();
    let mut letters = BTreeMap::new();
    for s in &p.sensors {
        if let Some((l, _)) = split_tag(&s.tag) {
            let words =
                read_tag(&format!("{l}-1")).map_or_else(|e| e, |w| w.replace(" · lazo 1", ""));
            letters.entry(l).or_insert(words);
        }
    }
    out.extend(
        letters
            .into_iter()
            .map(|(l, w)| row("Instrumentos (ISA-5.1)", l, w)),
    );
    let mut places: Vec<_> = p.sensors.iter().map(|s| s.location).collect();
    places.sort_by_key(|l| l.label());
    places.dedup();
    out.extend(
        places
            .into_iter()
            .map(|l| row("Burbujas (ISA-5.1)", l.symbol(), l.label())),
    );
    let mut kinds: Vec<_> = p.drawing.signals.iter().map(|l| l.kind).collect();
    kinds.sort_by_key(|k| k.label());
    kinds.dedup();
    out.extend(
        kinds
            .into_iter()
            .map(|k| row("Líneas de señal (ISA-5.1)", k.stroke(), k.label())),
    );
    let specs = || p.connections.iter().filter_map(|c| c.spec.as_ref());
    let mut services: Vec<_> = specs().map(|s| s.service).collect();
    services.sort_by_key(|s| s.code());
    services.dedup();
    out.extend(services.into_iter().map(|s| {
        row(
            "Servicios de tubería (ISO 20560-1)",
            s.code(),
            format!("{} · {}", s.label(), s.color().label()),
        )
    }));
    let mut classes: Vec<_> = specs()
        .filter_map(|s| p.pipe_classes.iter().find(|c| c.id == s.class_id))
        .map(|c| (c.code.clone(), c.name.clone()))
        .collect();
    classes.sort();
    classes.dedup();
    out.extend(
        classes
            .into_iter()
            .map(|(c, n)| row("Clases de tubería", c, n)),
    );
    let mut equipment = BTreeMap::new();
    for e in &p.equipment {
        if let Some((l, _)) = split_tag(&e.tag) {
            equipment
                .entry(l)
                .or_insert_with(|| e.kind.class().label().to_string());
        }
    }
    out.extend(
        equipment
            .into_iter()
            .map(|(l, c)| row("Equipos (ISO 10628)", l, c)),
    );
    out.extend(p.drawing.areas.iter().map(|a| {
        row(
            "Áreas (ISA-88)",
            a.code.clone(),
            format!("{} · {}", a.name, a.level.label()),
        )
    }));
    out
}

/// La leyenda en CSV (separado por comas, con comillas).
pub fn legend_csv(p: &Project) -> String {
    let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    std::iter::once("Grupo,Símbolo,Significado".to_string())
        .chain(
            legend(p)
                .iter()
                .map(|r| format!("{},{},{}", q(r.group), q(&r.symbol), q(&r.meaning))),
        )
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legend_lists_what_is_used() {
        let p = crate::test_support::project();
        let rows = legend(&p);
        assert!(
            rows.iter()
                .any(|r| r.symbol == "TT" && r.meaning.contains("temperatura"))
        );
        assert!(rows.iter().any(|r| r.symbol == "TK"));
        assert!(legend_csv(&p).starts_with("Grupo,"));
    }
}
