//! Pestaña «Almacenes y ubicaciones»: almacenes del proyecto, el elegido con su tipo y sus
//! ubicaciones en jerarquía (capacidad y temperatura), y las existencias por ubicación.

use brew_core::materials::WarehouseKind;
use brew_core::{Permission, Plant};
use ely_gpui_component::buttons::{Button, ButtonVariant};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::warehouse_edit::{LOC_CAP, LOC_CODE, LOC_MAX, LOC_MIN, LOC_NAME, WH_CODE, WH_NAME};
use crate::views::act_cx;
use crate::views::form::{self, Field, Submit, field};
use crate::views::rules::menu;
use crate::views::store_text::{lot_line, qty};

fn pick(id: String, label: String, on: bool) -> Button {
    Button::new(id, label).variant(if on {
        ButtonVariant::Primary
    } else {
        ButtonVariant::Outline
    })
}

pub fn warehouses_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let inv = &p.inventory;
    let can = plant.can(&w.user, Permission::AdjustInventory);
    let s = &w.form.warehouse;
    let Some(d) = s.draft.as_ref() else {
        return div().p_4().child("Nada que editar.").into_any_element();
    };
    let saved = inv.warehouses.iter().any(|x| x.id == d.id);
    let list = form::section("Almacenes", "Elige uno para editarlo.", cx).child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(inv.warehouses.iter().map(|x| {
                let id = x.id.clone();
                pick(
                    format!("alm-{}", x.id),
                    format!("{} · {} ({})", x.code, x.name, x.kind.label()),
                    x.id == d.id,
                )
                .on_click(act_cx(this, move |w, cx| {
                    w.pick_warehouse(Some(id.clone()), cx)
                }))
            }))
            .child(
                Button::new("alm-nuevo", "Almacén nuevo")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act_cx(this, |w, cx| w.pick_warehouse(None, cx))),
            ),
    );
    let f = |key, label| Field::new(key, "", label);
    let ident = form::section("Almacén elegido", "", cx)
        .child(
            form::grid("alm-campos").children(
                [
                    f(WH_CODE, "Código").required(),
                    f(WH_NAME, "Nombre").required(),
                ]
                .iter()
                .map(|x| field(w, x, None, &[], cx)),
            ),
        )
        .child(menu(
            "alm-tipo",
            format!("Tipo: {}", d.kind.label()),
            WarehouseKind::ALL
                .iter()
                .map(|k| (*k, k.label().to_string())),
            can,
            this,
            |w, k, _| w.change_warehouse(|x, _| x.kind = k),
        ))
        .child(form::fact(
            "Cuarentena",
            "Lo que está en un almacén de cuarentena no se aparta ni se consume; un lote \
             rechazado pasa solo a la primera ubicación de cuarentena."
                .into(),
            cx,
        ));
    let used = inv.used_locations();
    let here = d.locations.get(s.at);
    let locations = form::section(
        "Ubicaciones",
        "Zona › estante › posición. Una ubicación con lotes o traspasos no se quita.",
        cx,
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(d.locations.iter().enumerate().map(|(i, l)| {
                pick(format!("ub-{i}"), d.path(&l.id), i == s.at)
                    .on_click(act_cx(this, move |w, cx| w.pick_location(i, cx)))
            })),
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(
                Button::new("ub-hermana", "Agregar al mismo nivel")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act_cx(this, |w, cx| w.add_location(false, cx))),
            )
            .child(
                Button::new("ub-hija", "Agregar dentro")
                    .variant(ButtonVariant::Ghost)
                    .disabled(!can)
                    .on_click(act_cx(this, |w, cx| w.add_location(true, cx))),
            )
            .child(
                Button::new("ub-quitar", "Quitar ubicación")
                    .variant(ButtonVariant::Ghost)
                    .disabled(
                        !can || d.locations.len() <= 1
                            || here.is_some_and(|l| used.contains(&l.id)),
                    )
                    .on_click(act_cx(this, |w, cx| w.remove_location(cx))),
            ),
    )
    .child(
        form::grid("ub-campos").children(
            [
                f(LOC_CODE, "Código")
                    .required()
                    .help("Único en el proyecto"),
                f(LOC_NAME, "Nombre"),
                f(LOC_CAP, "Capacidad").help("Suma de lo guardado, en la unidad de cada material"),
                f(LOC_MIN, "Temperatura mínima").unit("°C"),
                f(LOC_MAX, "Temperatura máxima").unit("°C"),
            ]
            .iter()
            .map(|x| field(w, x, None, &[], cx)),
        ),
    )
    .child(menu(
        "ub-padre",
        format!(
            "Dentro de: {}",
            here.and_then(|l| l.parent.as_ref())
                .map_or("nada (raíz)".to_string(), |p| d.path(p))
        ),
        std::iter::once((None, "Nada (raíz)".to_string())).chain(
            d.locations
                .iter()
                .filter(|l| here.is_none_or(|h| h.id != l.id))
                .map(|l| (Some(l.id.clone()), d.path(&l.id))),
        ),
        can,
        this,
        |w, parent, _| {
            w.change_warehouse(|x, at| {
                if let Some(l) = x.locations.get_mut(at) {
                    l.parent = parent;
                }
            })
        },
    ));
    let stock = form::section(
        "Existencias por ubicación",
        "Lo guardado, desde los movimientos.",
        cx,
    )
    .children(d.locations.iter().map(|l| {
        let lots = inv.stock_at(&l.id);
        let total: f64 = lots.iter().map(|(_, q)| q).sum();
        let cap = l
            .capacity
            .map_or(String::new(), |c| format!(" de {}", qty(c)));
        div()
            .flex()
            .flex_col()
            .text_sm()
            .child(format!("{} · {}{cap}", d.path(&l.id), qty(total)))
            .children(
                lots.iter()
                    .map(|(id, _)| div().pl_3().text_xs().child(lot_line(p, id))),
            )
    }));
    let blocked = (!can).then(|| "Tu rol no puede ajustar el inventario.".to_string());
    form::sheet(
        "pagina-almacenes",
        "Almacenes y ubicaciones".into(),
        "Dónde se guarda cada lote: recepción, traspasos y cuarentena.",
        vec![
            list.into_any_element(),
            ident.into_any_element(),
            locations.into_any_element(),
            stock.into_any_element(),
        ],
        Submit {
            label: "Guardar almacén",
            run: |w, cx| w.save_warehouse(cx),
            allowed: can,
            blocked,
            notice: w.status.clone(),
            extra: vec![(
                "Quitar almacén",
                ButtonVariant::Outline,
                can && saved,
                |w, cx| w.remove_warehouse(cx),
            )],
        },
        this,
        cx,
    )
}
