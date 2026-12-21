//! Pestaña «Clases de material»: las clases del proyecto, la elegida con sus reglas (unidad,
//! modelo, lote, caducidad, política, inspección, almacén y almacenamiento) y la clase de cada
//! material.

use brew_core::materials::{MaterialKind, MaterialUnit};
use brew_core::{Permission, PickPolicy, Plant};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::class_edit::{MC_CODE, MC_MAX, MC_MIN, MC_NAME, MC_STORAGE};
use crate::views::act_cx;
use crate::views::form::{self, Field, Submit, field};
use crate::views::rules::menu;

fn yes_no(v: bool) -> &'static str {
    if v { "sí" } else { "no" }
}

pub fn classes_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let inv = &plant.project.inventory;
    let can = plant.can(&w.user, Permission::AdjustInventory);
    let Some(d) = w.form.class.draft.as_ref() else {
        return div().p_4().child("Nada que editar.").into_any_element();
    };
    let saved = inv.class(&d.id).is_some();
    let list = form::section("Clases del proyecto", "Elige una para editarla.", cx).child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(inv.classes.iter().map(|c| {
                let id = c.id.clone();
                Button::new(format!("mc-{}", c.id), format!("{} · {}", c.code, c.name))
                    .variant(if c.id == d.id {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .on_click(act_cx(this, move |w, cx| {
                        w.pick_class(Some(id.clone()), cx)
                    }))
            }))
            .child(
                Button::new("mc-nueva", "Clase nueva")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act_cx(this, |w, cx| w.pick_class(None, cx))),
            ),
    );
    let f = |key, label| Field::new(key, "", label);
    let ident = form::section("Clase elegida", "", cx)
        .child(
            form::grid("mc-campos").children(
                [
                    f(MC_CODE, "Código").required(),
                    f(MC_NAME, "Nombre").required(),
                ]
                .iter()
                .map(|x| field(w, x, None, &[], cx)),
            ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(menu(
                    "mc-unidad",
                    format!("Unidad base: {}", d.unit.symbol()),
                    MaterialUnit::ALL
                        .iter()
                        .map(|u| (*u, u.symbol().to_string())),
                    can,
                    this,
                    |w, u, _| w.change_class_draft(|c| c.unit = u),
                ))
                .child(menu(
                    "mc-modelo",
                    format!("Se simula como: {}", d.model.label()),
                    MaterialKind::ALL
                        .iter()
                        .map(|k| (*k, k.label().to_string())),
                    can,
                    this,
                    |w, k, _| w.change_class_draft(|c| c.model = k),
                )),
        );
    let flags = [(true, "Sí".to_string()), (false, "No".to_string())];
    let rules = form::section(
        "Reglas de almacén",
        "Lo que la clase no fija lo decide la configuración del proyecto.",
        cx,
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(menu(
                "mc-lote",
                format!("Pide lote del proveedor: {}", yes_no(d.requires_lot)),
                flags.clone(),
                can,
                this,
                |w, v, _| w.change_class_draft(|c| c.requires_lot = v),
            ))
            .child(menu(
                "mc-caducidad",
                format!("Pide caducidad: {}", yes_no(d.requires_expiry)),
                flags.clone(),
                can,
                this,
                |w, v, _| w.change_class_draft(|c| c.requires_expiry = v),
            ))
            .child(menu(
                "mc-inspeccion",
                format!("Inspección obligatoria: {}", yes_no(d.inspection)),
                flags,
                can,
                this,
                |w, v, _| w.change_class_draft(|c| c.inspection = v),
            ))
            .child(menu(
                "mc-politica",
                format!(
                    "Salida: {}",
                    d.policy.map_or("la del proyecto", PickPolicy::label)
                ),
                [
                    (None, "La del proyecto".to_string()),
                    (Some(PickPolicy::Fefo), PickPolicy::Fefo.label().into()),
                    (Some(PickPolicy::Fifo), PickPolicy::Fifo.label().into()),
                ],
                can,
                this,
                |w, v, _| w.change_class_draft(|c| c.policy = v),
            ))
            .child(menu(
                "mc-almacen",
                format!(
                    "Se recibe en: {}",
                    d.warehouse
                        .as_ref()
                        .and_then(|id| inv.warehouses.iter().find(|x| &x.id == id))
                        .map_or("el de la configuración".to_string(), |x| x.name.clone())
                ),
                std::iter::once((None, "El de la configuración".to_string())).chain(
                    inv.warehouses
                        .iter()
                        .map(|x| (Some(x.id.clone()), format!("{} · {}", x.code, x.name))),
                ),
                can,
                this,
                |w, v, _| w.change_class_draft(|c| c.warehouse = v),
            )),
    )
    .child(
        form::grid("mc-almacenaje").children(
            [
                f(MC_MIN, "Temperatura mínima").unit("°C"),
                f(MC_MAX, "Temperatura máxima").unit("°C"),
                f(MC_STORAGE, "Otras condiciones"),
            ]
            .iter()
            .map(|x| field(w, x, None, &[], cx)),
        ),
    );
    let class_name = |id: Option<&brew_core::ElementId>| {
        id.and_then(|id| inv.class(id))
            .map_or("sin clase".to_string(), |c| {
                format!("{} · {}", c.code, c.name)
            })
    };
    let materials = form::section(
        "Clase de cada material",
        "La clase debe tener la unidad y el modelo del material.",
        cx,
    )
    .children(inv.materials.iter().map(|m| {
        let mid = m.id.clone();
        div().flex().items_center().gap_2().text_sm().child(menu(
            format!("mc-de-{}", m.id),
            format!(
                "{} · {} ({}): {}",
                m.code,
                m.name,
                m.unit.symbol(),
                class_name(m.class.as_ref())
            ),
            std::iter::once((None, "Sin clase".to_string())).chain(
                inv.classes
                    .iter()
                    .map(|c| (Some(c.id.clone()), format!("{} · {}", c.code, c.name))),
            ),
            can,
            this,
            move |w, v, _| w.assign_class(mid.clone(), v),
        ))
    }));
    let used = inv
        .materials
        .iter()
        .any(|m| m.class.as_ref() == Some(&d.id));
    form::sheet(
        "pagina-clases-material",
        "Clases de material".into(),
        "Reglas por clase de material: unidad, lote, caducidad, política, inspección y almacenamiento.",
        vec![
            list.into_any_element(),
            ident.into_any_element(),
            rules.into_any_element(),
            materials.into_any_element(),
        ],
        Submit {
            label: "Guardar clase",
            run: |w, cx| w.save_material_class(cx),
            allowed: can,
            blocked: (!can).then(|| "Tu rol no puede ajustar el inventario.".to_string()),
            notice: w.status.clone(),
            extra: vec![(
                "Quitar clase",
                ButtonVariant::Outline,
                can && saved && !used,
                |w, cx| w.remove_material_class(cx),
            )],
        },
        this,
        cx,
    )
}
