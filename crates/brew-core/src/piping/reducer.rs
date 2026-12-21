//! DN de la línea contra el de las boquillas que une: si difieren, la línea necesita una
//! reducción (accesorio `Reducer`) por cada extremo distinto.

use crate::connection::{Connection, PortRef};
use crate::project::Project;

use super::{Fitting, PipeSpec};

fn port_dn(p: &Project, r: &PortRef) -> Option<u16> {
    let e = p.equipment(&r.element_id)?;
    e.ports.iter().find(|q| q.id == r.port_id)?.dn
}

/// Aviso por cada extremo con otro DN que no tiene su reducción.
pub fn missing(p: &Project, c: &Connection, spec: &PipeSpec) -> Vec<String> {
    let ends: Vec<(String, u16)> = [&c.from, &c.to]
        .into_iter()
        .filter_map(|r| {
            let dn = port_dn(p, r).filter(|dn| *dn != spec.dn)?;
            let tag = p.equipment(&r.element_id).map_or("", |e| e.tag.as_str());
            Some((format!("{tag}.{}", r.port_id), dn))
        })
        .collect();
    let reducers: u32 = spec
        .fittings
        .iter()
        .filter(|f| f.fitting == Fitting::Reducer)
        .map(|f| f.count)
        .sum();
    ends.iter()
        .skip(reducers as usize)
        .map(|(port, dn)| {
            format!(
                "DN{} contra DN{dn} de {port}: falta una reducción en la línea",
                spec.dn
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::piping::{InlineFitting, Service};
    use crate::test_support::project;

    #[test]
    fn a_port_with_another_dn_needs_a_reducer() {
        let mut p = project();
        let Some(c) = p.connections.first().cloned() else {
            panic!("sin líneas")
        };
        let mut spec = PipeSpec::for_service(Service::Wort);
        spec.dn = 25;
        assert!(missing(&p, &c, &spec).is_empty());
        let Some(e) = p.equipment_mut(&c.from.element_id) else {
            panic!("sin equipo")
        };
        for q in &mut e.ports {
            q.dn = Some(40);
        }
        assert_eq!(missing(&p, &c, &spec).len(), 1);
        spec.fittings.push(InlineFitting {
            fitting: Fitting::Reducer,
            count: 1,
        });
        assert!(missing(&p, &c, &spec).is_empty());
    }
}
