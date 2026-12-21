//! Validador de nomenclatura del P&ID: tags de equipo con forma LETRAS-número, tags de
//! instrumento con letras ISA-5.1 y número de lazo, elementos fuera de toda área, números que
//! no caen en la serie de su área y líneas de señal sin extremo. Son avisos de diseño: no
//! impiden guardar ni simular.

use super::numbering::{split_tag, tag_number};
use crate::catalog::isa_letters::letters_problem;
use crate::id::ElementId;
use crate::project::Project;

#[derive(Debug, Clone, PartialEq)]
pub struct NameProblem {
    pub id: ElementId,
    pub tag: String,
    pub message: String,
}

pub fn problems(p: &Project) -> Vec<NameProblem> {
    let mut out = Vec::new();
    let mut add = |id: &ElementId, tag: &str, message: String| {
        out.push(NameProblem {
            id: id.clone(),
            tag: tag.to_string(),
            message,
        })
    };
    let zoned = !p.drawing.areas.is_empty();
    for e in &p.equipment {
        if split_tag(&e.tag).is_none() {
            add(
                &e.id,
                &e.tag,
                format!(
                    "«{}» no tiene la forma LETRAS-número (TK-101, P-102)",
                    e.tag
                ),
            );
        }
        match (p.area_of(e), p.series_area(e)) {
            (None, _) if zoned => add(&e.id, &e.tag, "fuera de toda área".into()),
            (_, Some(a)) => {
                if let Some(n) = tag_number(&e.tag).filter(|n| !a.in_series(*n)) {
                    add(
                        &e.id,
                        &e.tag,
                        format!(
                            "el número {n} no corresponde al área {} (serie {}–{})",
                            a.title(),
                            a.series,
                            a.series + 99
                        ),
                    );
                }
            }
            _ => {}
        }
    }
    for s in &p.sensors {
        match split_tag(&s.tag) {
            None => add(
                &s.id,
                &s.tag,
                format!("«{}» no tiene número de lazo (TT-101)", s.tag),
            ),
            Some((letters, _)) => {
                if let Some(why) = letters_problem(&letters) {
                    add(&s.id, &s.tag, why);
                }
            }
        }
    }
    let exists = |id: &ElementId| p.sensor(id).is_some() || p.equipment(id).is_some();
    for l in &p.drawing.signals {
        if !exists(&l.from) || !exists(&l.to) {
            add(
                &l.id,
                &l.id.0,
                "línea de señal sin uno de sus extremos".into(),
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawing::Area;
    use crate::units::PositionMm;

    #[test]
    fn flags_area_and_letters() {
        let mut p = crate::test_support::project();
        assert!(problems(&p).is_empty(), "{:?}", problems(&p));
        let far = PositionMm { x: -10.0, y: -10.0 };
        p.drawing.areas.push(Area::rect(
            ElementId::new("a"),
            "200",
            "Otra",
            far,
            PositionMm { x: -5.0, y: -5.0 },
        ));
        assert!(
            problems(&p)
                .iter()
                .any(|x| x.message == "fuera de toda área")
        );
        p.drawing.areas[0].points = Area::rect(
            ElementId::new("a"),
            "200",
            "",
            PositionMm { x: -1e6, y: -1e6 },
            PositionMm { x: 1e6, y: 1e6 },
        )
        .points;
        assert!(
            problems(&p)
                .iter()
                .any(|x| x.message.contains("no corresponde al área"))
        );
        p.sensors[0].tag = "QX-101".into();
        assert!(problems(&p).iter().any(|x| x.tag == "QX-101"));
    }
}
