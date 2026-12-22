//! Páginas de alta del almacén y de usuarios: recepción de material en pasos, ajuste o
//! devolución con motivo, y usuario nuevo. Lo que se acepta lo decide el dominio al guardar;
//! aquí solo se marca lo obligatorio y se deshabilita el botón mientras falte.

use brew_core::{Permission, Plant};
use ely_gpui_component::{
    buttons::ButtonVariant,
    menus::{DropdownMenu, Menu, MenuItem},
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement};

use super::form::{self, Field, Submit, field};
use crate::app::PlantWindow;
use crate::app::store_form::NEW_USER;

const DOCUMENT: [Field; 3] = [
    Field::new("documento", "", "Factura o remisión").required(),
    Field::new("lote", "", "Lote del proveedor")
        .required()
        .help("Se guarda para la trazabilidad hacia el proveedor"),
    Field::new("orden", "", "Orden de compra"),
];
const AMOUNT: [Field; 3] = [
    Field::new("cantidad", "", "Cantidad").required(),
    Field::new("caduca", "", "Caducidad")
        .help("AAAA-MM-DD; el consumo sigue FEFO: primero lo que caduca antes"),
    Field::new("precio", "", "Precio por unidad")
        .help("De la factura, en la moneda de Costos; valoriza lo que se consuma de este lote. Vacío: el costo estándar del material"),
];
const PLACE: Field = Field::new("ubicacion", "", "Ubicación")
    .help("Código o nombre de una ubicación; vacío: la primera del almacén de la configuración");
const ADJUST: [Field; 3] = [
    Field::new("ajuste-lote", "", "Lote interno")
        .required()
        .help("Por ejemplo L-0002"),
    Field::new("ajuste-cantidad", "", "Cantidad")
        .required()
        .help("Con signo para un ajuste: −2 resta, 3 suma. En una devolución, lo que sale"),
    Field::new("ajuste-motivo", "", "Motivo")
        .required()
        .help("Obligatorio: un movimiento no se edita, se corrige con otro que diga por qué"),
];

fn missing(w: &PlantWindow, keys: &[&str], cx: &App) -> bool {
    keys.iter().any(|k| w.form.text(k, cx).is_empty())
}

fn number_ok(w: &PlantWindow, key: &str, cx: &App) -> bool {
    crate::app::store_form::number(&w.form.text(key, cx)).is_finite()
}

pub fn receive_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let inv = &plant.project.inventory;
    let picked = w.form.material.as_ref().and_then(|m| inv.material(m));
    let choose = inv.materials.iter().fold(Menu::new(), |menu, m| {
        let (this, id) = (this.clone(), m.id.clone());
        menu.item(
            MenuItem::new(format!("{} · {}", m.code, m.name)).on_click(move |_, cx| {
                this.update(cx, |w, cx| {
                    w.form.material = Some(id.clone());
                    cx.notify();
                })
            }),
        )
    });
    let supplier = picked
        .and_then(|m| m.supplier_id.as_ref())
        .and_then(|s| inv.supplier(s))
        .map_or("el primero del catálogo".to_string(), |s| s.name.clone());
    let unit = picked.map(|m| m.unit.symbol().to_string());
    let can = plant.can(&w.user, Permission::ReceiveMaterial);
    let blocked = if !can {
        Some("Tu rol no puede recibir material.".to_string())
    } else if picked.is_none() {
        Some("Elige el material que llega.".into())
    } else if missing(w, &["documento", "lote", "cantidad"], cx) {
        Some("Faltan el documento, el lote o la cantidad.".into())
    } else if !number_ok(w, "cantidad", cx) {
        Some("La cantidad no es un número.".into())
    } else {
        None
    };
    let body = vec![
        form::section("1. Material", &format!("Proveedor: {supplier}"), cx)
            .child(
                DropdownMenu::new(
                    "recibir-material",
                    picked.map_or("Elegir material".into(), |m| {
                        format!("{} · {}", m.code, m.name)
                    }),
                    choose,
                )
                .icon(IconName::Box)
                .variant(ButtonVariant::Outline),
            )
            .into_any_element(),
        form::section("2. Documento y lote del proveedor", "", cx)
            .child(
                form::grid("recibir-doc")
                    .children(DOCUMENT.iter().map(|f| field(w, f, None, &[], cx))),
            )
            .into_any_element(),
        form::section("3. Cantidad, caducidad y precio", "", cx)
            .child(
                form::grid("recibir-cantidad")
                    .child(field(w, &AMOUNT[0], unit, &[], cx))
                    .child(field(w, &AMOUNT[1], None, &[], cx))
                    .child(field(w, &AMOUNT[2], None, &[], cx)),
            )
            .into_any_element(),
        form::section("4. Ubicación", "", cx)
            .child(form::grid("recibir-lugar").child(field(w, &PLACE, None, &[], cx)))
            .into_any_element(),
    ];
    form::sheet(
        "dlg-recibir",
        "Recibir material".into(),
        "El lote entra en cuarentena hasta que se apruebe en la inspección.",
        body,
        Submit {
            label: "Recibir",
            run: |w, cx| w.receive(cx),
            allowed: can,
            blocked,
            notice: w.status.clone(),
            extra: Vec::new(),
        },
        this,
        cx,
    )
}

pub fn adjust_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let can = plant.can(&w.user, Permission::AdjustInventory);
    let blocked = if !can {
        Some("Tu rol no puede ajustar el inventario.".to_string())
    } else if missing(w, &["ajuste-lote", "ajuste-cantidad", "ajuste-motivo"], cx) {
        Some("Faltan el lote, la cantidad o el motivo.".into())
    } else if !number_ok(w, "ajuste-cantidad", cx) {
        Some("La cantidad no es un número.".into())
    } else {
        None
    };
    let inv = &plant.project.inventory;
    let to = w.form.warehouse.transfer_to.as_ref();
    let body = vec![
        form::section("Movimiento", "", cx)
            .child(form::grid("ajuste").children(ADJUST.iter().map(|f| field(w, f, None, &[], cx))))
            .into_any_element(),
        form::section(
            "Traspaso",
            "Mueve el lote entero; la cantidad no se usa. Salir de cuarentena lo libera.",
            cx,
        )
        .child(crate::views::rules::menu(
            "traspaso-destino",
            format!(
                "Destino: {}",
                to.and_then(|t| inv.locations().find(|(_, l)| &l.id == t))
                    .map_or("elige una ubicación".to_string(), |(a, l)| format!(
                        "{} › {}",
                        a.code,
                        a.path(&l.id)
                    ))
            ),
            inv.locations()
                .map(|(a, l)| (l.id.clone(), format!("{} › {}", a.code, a.path(&l.id)))),
            can,
            this,
            |w, id, _| w.form.warehouse.transfer_to = Some(id),
        ))
        .into_any_element(),
    ];
    form::sheet(
        "dlg-ajuste",
        "Ajuste, devolución o traspaso".into(),
        "Corrige existencias, devuelve al proveedor o cambia de ubicación. El movimiento original no cambia.",
        body,
        Submit {
            label: "Ajustar",
            run: |w, cx| w.adjust(false, cx),
            allowed: can,
            blocked: blocked.clone(),
            notice: w.status.clone(),
            extra: vec![
                (
                    "Devolver al proveedor",
                    ButtonVariant::Secondary,
                    can && blocked.is_none(),
                    |w, cx| w.adjust(true, cx),
                ),
                (
                    "Traspasar",
                    ButtonVariant::Secondary,
                    can && to.is_some() && !missing(w, &["ajuste-lote"], cx),
                    |w, cx| w.transfer_lot(cx),
                ),
            ],
        },
        this,
        cx,
    )
}

pub fn user_form(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let can = plant.can(&w.user, Permission::ManageUsers);
    let name = Field::new(NEW_USER.0, "", "Nombre").required();
    let blocked = if !can {
        Some("Tu rol no puede gestionar usuarios.".to_string())
    } else if missing(w, &[NEW_USER.0], cx) {
        Some("Escribe el nombre.".into())
    } else {
        None
    };
    form::sheet(
        "dlg-usuario",
        "Usuario nuevo".into(),
        "Entra con el rol Operador; el rol se cambia después en la lista.",
        vec![
            form::grid("usuario")
                .child(field(w, &name, None, &[], cx))
                .into_any_element(),
        ],
        Submit {
            label: "Agregar usuario",
            run: |w, cx| w.add_user(cx),
            allowed: can,
            blocked,
            notice: w.status.clone(),
            extra: Vec::new(),
        },
        this,
        cx,
    )
}
