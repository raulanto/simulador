//! Numeración por área: el área 100 lleva TK-101, P-102… (de 100 a 199); la 200, la serie 2xx. Renumerar
//! propone los tags nuevos de los equipos del área (de izquierda a derecha y de arriba abajo)
//! y lleva con ellos los instrumentos de su lazo (TT-101 sigue a TK-101). Nada se renumera solo.

use std::collections::{HashMap, HashSet};

use crate::id::ElementId;
use crate::project::Project;

/// «TT-101A» → («TT», 101, «A»); nada si no tiene letras, guion y número.
pub fn split_tag(tag: &str) -> Option<(String, String)> {
    let (head, tail) = tag.split_once('-')?;
    let ok = !head.is_empty()
        && head.chars().all(|c| c.is_ascii_uppercase())
        && tail.starts_with(|c: char| c.is_ascii_digit());
    ok.then(|| (head.to_string(), tail.to_string()))
}

/// El número de lazo o de equipo de un tag: «TT-101A» → 101.
pub fn tag_number(tag: &str) -> Option<u32> {
    let (_, tail) = split_tag(tag)?;
    tail.chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .ok()
}

fn with_number(tag: &str, number: u32) -> Option<String> {
    let (head, tail) = split_tag(tag)?;
    let suffix: String = tail.chars().skip_while(char::is_ascii_digit).collect();
    Some(format!("{head}-{number}{suffix}"))
}

/// Un cambio de tag propuesto.
#[derive(Debug, Clone, PartialEq)]
pub struct Renumber {
    pub id: ElementId,
    pub sensor: bool,
    pub from: String,
    pub to: String,
}

/// Los tags nuevos para los equipos del área y sus instrumentos; vacío si ya están bien o si
/// el área no tiene serie.
pub fn renumber(p: &Project, area: &ElementId) -> Vec<Renumber> {
    let Some(a) = p.drawing.area(area).filter(|a| a.series > 0) else {
        return Vec::new();
    };
    // Los equipos que numera esta área: los suyos y los de sus celdas sin serie propia.
    let mut members: Vec<&crate::Equipment> = p
        .equipment
        .iter()
        .filter(|e| p.series_area(e).is_some_and(|s| &s.id == area))
        .collect();
    // Por filas de 500 mm, de arriba abajo, y en cada fila de izquierda a derecha.
    members.sort_by(|x, y| {
        let row = |e: &crate::Equipment| (e.position.y / 500.0).floor() as i64;
        row(x)
            .cmp(&row(y))
            .then(x.position.x.total_cmp(&y.position.x))
    });
    let moving: HashSet<&ElementId> = members.iter().map(|e| &e.id).collect();
    let mut taken: HashSet<String> = p
        .equipment
        .iter()
        .filter(|e| !moving.contains(&e.id))
        .map(|e| e.tag.clone())
        .collect();
    let mut out = Vec::new();
    // Número nuevo de cada equipo, para los instrumentos de su lazo.
    let mut numbers: HashMap<&ElementId, u32> = HashMap::new();
    let mut next = a.series + 1;
    // shortcut: empieza en serie+1 (TK-101), así que un XV-100 pasa a 1xx; si se quiere
    // conservar el 100, renombrarlo a mano después.
    for e in members {
        if tag_number(&e.tag).is_none() {
            continue;
        }
        let new_tag = loop {
            let Some(t) = with_number(&e.tag, next) else {
                break None;
            };
            next += 1;
            if !taken.contains(&t) {
                break Some(t);
            }
        };
        let Some(new_tag) = new_tag else { continue };
        taken.insert(new_tag.clone());
        numbers.insert(&e.id, next - 1);
        if new_tag != e.tag {
            out.push(Renumber {
                id: e.id.clone(),
                sensor: false,
                from: e.tag.clone(),
                to: new_tag,
            });
        }
    }
    // Instrumentos de los equipos movidos cuyo lazo es el número viejo del equipo.
    for s in &p.sensors {
        let Some(h) = p.equipment(&s.equipment_id) else {
            continue;
        };
        let Some(&new) = numbers
            .get(&h.id)
            .filter(|_| tag_number(&s.tag).is_some() && tag_number(&s.tag) == tag_number(&h.tag))
        else {
            continue;
        };
        if let Some(t) = with_number(&s.tag, new).filter(|t| *t != s.tag) {
            out.push(Renumber {
                id: s.id.clone(),
                sensor: true,
                from: s.tag.clone(),
                to: t,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_tags() {
        assert_eq!(split_tag("TT-101A"), Some(("TT".into(), "101A".into())));
        assert_eq!(tag_number("TT-101A"), Some(101));
        assert_eq!(split_tag("Bomba"), None);
        assert_eq!(with_number("P-101", 203).as_deref(), Some("P-203"));
    }
}
