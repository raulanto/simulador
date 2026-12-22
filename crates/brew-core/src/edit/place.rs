//! Colocar un símbolo del banco (\`drawing::library\`): un equipo con el modelo, prefijo, tamaño
//! y dibujo del símbolo, o una marca del dibujo. Los instrumentos se montan con \`AddSensor\` o
//! \`AddSensorOnPipe\`, porque necesitan dónde ir.

use super::{Edit, Placed};
use crate::catalog::{base_catalog, base_id};
use crate::command::CommandError;
use crate::drawing::library::{Place, symbol};
use crate::drawing::{Annotation, AnnotationKind};
use crate::id::ElementId;
use crate::layout::{Grid, new_equipment};
use crate::project::Project;
use crate::units::{PositionMm, SizeMm};

pub(super) fn place_symbol(
    p: &Project,
    key: &str,
    position: PositionMm,
    grid: Grid,
) -> Result<Edit, CommandError> {
    let s = symbol(key)
        .ok_or_else(|| CommandError::InvalidParameter(format!("no hay símbolo «{key}»")))?;
    match s.place {
        Place::Equipment { kind, prefix, size } => {
            // El tipo del proyecto para ese modelo; si no lo tiene, el de base.
            let base = base_catalog();
            let ty = p
                .component(&base_id(kind))
                .or_else(|| p.catalog.iter().find(|t| t.model == kind))
                .or_else(|| base.iter().find(|t| t.model == kind))
                .ok_or_else(|| CommandError::InvalidParameter(format!("sin tipo para {kind:?}")))?;
            let mut e = new_equipment(p, ty, grid.snap_position(position));
            e.tag = crate::layout::catalog::next_tag(p, prefix);
            e.id = ElementId::new(e.tag.to_lowercase());
            if p.equipment(&e.id).is_some() {
                e.id = ElementId::new(format!("{}-{}", e.id, p.equipment.len()));
            }
            e.size = SizeMm {
                width: size.0,
                height: size.1,
            };
            e.style.symbol = Some(key.to_string());
            // Una resistencia, extractor o difusor soltado sobre un recipiente queda anclado.
            if let Some(host) = crate::equipment::anchor::host_under(p, &e) {
                e.mounted_on = Some(host);
                e.constraints = Some(e.constraints.unwrap_or_default());
            }
            Ok(Edit::Add(Placed {
                index: p.equipment.len(),
                equipment: e,
                sensors: vec![],
                connections: vec![],
            }))
        }
        Place::Note => {
            let mut d = p.drawing.clone();
            d.annotations.push(Annotation {
                id: d.next_id("nota"),
                kind: AnnotationKind::Text,
                points: vec![grid.snap_position(position)],
                text: s.label.to_string(),
                symbol: Some(key.to_string()),
            });
            Ok(Edit::Drawing {
                label: format!("{} colocado", s.name),
                from: Box::new(p.drawing.clone()),
                to: Box::new(d),
            })
        }
        Place::Instrument(_) => Err(CommandError::InvalidParameter(format!(
            "{} es un instrumento: suéltalo sobre un equipo o una tubería",
            s.name
        ))),
    }
}
