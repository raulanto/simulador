//! Configuración de la línea: formato, insumos y máquinas en orden.

use brew_core::packaging::Packaging;
use brew_core::{ElementId, EquipmentKind, MaterialKind, Plant};
use ely_gpui_component::layout::{Accordion, AccordionItem};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::doc_fields::{num, pick, row, text};

type K = Packaging;

fn id_or_none(v: &str) -> Option<ElementId> {
    (!v.is_empty()).then(|| ElementId::new(v))
}

/// Materiales del catálogo de un tipo, con «(ninguno)».
fn materials(plant: &Plant, kind: MaterialKind) -> Vec<(String, String)> {
    std::iter::once((String::new(), "(ninguno)".to_string()))
        .chain(
            plant
                .project
                .inventory
                .materials
                .iter()
                .filter(|m| m.kind == kind)
                .map(|m| (m.id.0.clone(), m.name.clone())),
        )
        .collect()
}

fn general(k: &K, plant: &Plant, can: bool, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let p = &plant.project;
    let vessels = std::iter::once((String::new(), "(ninguno)".to_string()))
        .chain(
            p.equipment
                .iter()
                .filter(|e| {
                    matches!(
                        e.kind,
                        EquipmentKind::BrightTank | EquipmentKind::Fermenter | EquipmentKind::Tank
                    )
                })
                .map(|e| (e.id.0.clone(), e.tag.clone())),
        )
        .collect();
    let src = k.source_id.as_ref().map_or("", |s| s.0.as_str());
    div()
        .flex()
        .flex_col()
        .child(
            row(cx)
                .child(pick::<K>(
                    "env-origen".into(),
                    "Tanque de origen",
                    vessels,
                    src,
                    can,
                    this,
                    |k, v| k.source_id = id_or_none(&v),
                ))
                .child(num::<K>(
                    "env-ml".into(),
                    "Botella",
                    "mL",
                    "",
                    k.bottle_ml,
                    this,
                    |k, v| k.bottle_ml = v,
                ))
                .child(num::<K>(
                    "env-sd".into(),
                    "Variación del llenado",
                    "mL",
                    "Desviación estándar del volumen que deja la llenadora",
                    k.fill_sd_ml,
                    this,
                    |k, v| k.fill_sd_ml = v,
                ))
                .child(num::<K>(
                    "env-min".into(),
                    "Llenado mínimo",
                    "mL",
                    "Menos que esto se rechaza y la cerveza es merma",
                    k.min_fill_ml,
                    this,
                    |k, v| k.min_fill_ml = v,
                )),
        )
        .child(
            row(cx)
                .child(num::<K>(
                    "env-caja".into(),
                    "Botellas por caja",
                    "",
                    "",
                    f64::from(k.case_size),
                    this,
                    |k, v| k.case_size = v.max(0.0) as u32,
                ))
                .child(num::<K>(
                    "env-tarima".into(),
                    "Cajas por tarima",
                    "",
                    "",
                    f64::from(k.cases_per_pallet),
                    this,
                    |k, v| k.cases_per_pallet = v.max(0.0) as u32,
                ))
                .child(num::<K>(
                    "env-co2".into(),
                    "CO₂ por botella",
                    "kg",
                    "Purga y contrapresión de la llenadora",
                    k.co2_kg_per_bottle,
                    this,
                    |k, v| k.co2_kg_per_bottle = v,
                ))
                .child(text::<K>(
                    "env-ubic".into(),
                    "Ubicación del producto",
                    &k.location,
                    this,
                    |k, v| k.location = v,
                )),
        )
        .into_any_element()
}

fn inputs(k: &K, plant: &Plant, can: bool, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let sel = |v: &Option<ElementId>| v.as_ref().map_or(String::new(), |x| x.0.clone());
    row(cx)
        .child(pick::<K>(
            "env-m-bot".into(),
            "Botella",
            materials(plant, MaterialKind::Bottle),
            &sel(&k.bottle_id),
            can,
            this,
            |k, v| k.bottle_id = id_or_none(&v),
        ))
        .child(pick::<K>(
            "env-m-tap".into(),
            "Tapa",
            materials(plant, MaterialKind::Cap),
            &sel(&k.cap_id),
            can,
            this,
            |k, v| k.cap_id = id_or_none(&v),
        ))
        .child(pick::<K>(
            "env-m-eti".into(),
            "Etiqueta",
            materials(plant, MaterialKind::Label),
            &sel(&k.label_id),
            can,
            this,
            |k, v| k.label_id = id_or_none(&v),
        ))
        .child(pick::<K>(
            "env-m-caj".into(),
            "Caja",
            materials(plant, MaterialKind::Case),
            &sel(&k.case_id),
            can,
            this,
            |k, v| k.case_id = id_or_none(&v),
        ))
        .child(pick::<K>(
            "env-m-co2".into(),
            "CO₂",
            materials(plant, MaterialKind::Co2),
            &sel(&k.co2_id),
            can,
            this,
            |k, v| k.co2_id = id_or_none(&v),
        ))
        .child(pick::<K>(
            "env-m-pt".into(),
            "Producto terminado",
            materials(plant, MaterialKind::Packaged),
            &sel(&k.product_id),
            can,
            this,
            |k, v| k.product_id = id_or_none(&v),
        ))
        .into_any_element()
}

pub(super) fn settings(
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let k = &plant.project.packaging;
    Accordion::new("env-config")
        .multiple()
        .item(AccordionItem::new("Formato y producto").child(general(k, plant, can, this, cx)))
        .item(AccordionItem::new("Insumos por botella").child(inputs(k, plant, can, this, cx)))
        .item(
            AccordionItem::new(format!("Máquinas en orden ({})", k.stations.len()))
                .child(super::stations::stations(k, plant, can, this, cx)),
        )
        .into_any_element()
}
