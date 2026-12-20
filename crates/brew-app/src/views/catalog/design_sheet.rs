//! Ficha de diseño de un tipo de equipo: solo los datos que aplican a su clase ISO 14224
//! (volumen y presión para recipientes, DN y Kv para válvulas, tensión e IP para eléctricos…).

use brew_core::catalog::Design;
use brew_core::{EquipmentClass, EquipmentKind};
use ely_gpui_component::forms::{Choice, Select, Switch};
use gpui::{AnyElement, App, Entity, IntoElement, Styled, div};

use super::sheet;
use crate::app::PlantWindow;

/// Clave del formulario, campo de `Design`, etiqueta y ayuda con la norma cuando la hay.
const FIELDS: [(&str, &str, &str, &str); 13] = [
    (
        "dis-volumen",
        "nominal_l",
        "Volumen nominal (L)",
        "Capacidad útil del recipiente",
    ),
    (
        "dis-presion",
        "design_pressure_pa",
        "Presión de diseño (kPa, man.)",
        "0 si es atmosférico",
    ),
    (
        "dis-temperatura",
        "design_temp_c",
        "Temperatura de diseño (°C)",
        "Máxima de operación segura",
    ),
    (
        "dis-material",
        "material",
        "Material",
        "Designación EN 10088, por ejemplo 1.4301 (AISI 304)",
    ),
    (
        "dis-valvula",
        "valve_type",
        "Tipo de válvula",
        "Bola, mariposa, solenoide, retención",
    ),
    (
        "dis-actuador",
        "actuator",
        "Actuador",
        "Manual, neumático o eléctrico",
    ),
    ("dis-dn", "dn", "Diámetro nominal DN", "ISO 6708"),
    (
        "dis-kv",
        "kv",
        "Kv (m³/h)",
        "Caudal de agua con 1 bar de caída, IEC 60534-2-3",
    ),
    (
        "dis-caudal",
        "rated_flow_lps",
        "Caudal nominal (L/s)",
        "Punto de diseño, ISO 9906",
    ),
    (
        "dis-altura",
        "rated_head_m",
        "Altura nominal (m)",
        "Punto de diseño, ISO 9906",
    ),
    (
        "dis-tension",
        "voltage_v",
        "Tensión (V)",
        "Tensión de placa, IEC 60038",
    ),
    ("dis-fases", "phases", "Fases", "1 o 3"),
    (
        "dis-ip",
        "ip",
        "Grado de protección",
        "IEC 60529, por ejemplo IP55",
    ),
];

pub fn design_sheet(
    w: &PlantWindow,
    model: EquipmentKind,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Vec<AnyElement> {
    let class: EquipmentClass = model.class();
    let mut out: Vec<AnyElement> = vec![
        sheet::section("Ficha de diseño", cx).into_any_element(),
        sheet::fact(
            "Clase",
            format!("{} · {} (ISO 14224)", class.label(), class.group().label()),
            cx,
        )
        .into_any_element(),
    ];
    if Design::applies(class, "jacketed") {
        let this = this.clone();
        out.push(
            Switch::new("dis-camisa", w.form.jacketed)
                .label("Con camisa de enfriamiento o calentamiento")
                .on_change(move |v, _, cx| {
                    this.update(cx, |w, cx| {
                        w.form.jacketed = v;
                        cx.notify();
                    })
                })
                .into_any_element(),
        );
    }
    if Design::applies(class, "normally_open") {
        let this = this.clone();
        let pick = |v: Option<bool>| match v {
            Some(true) => "na",
            Some(false) => "nc",
            None => "-",
        };
        out.push(
            Select::new(
                "dis-posicion",
                [
                    Choice::new("-", "Sin dato"),
                    Choice::new("nc", "Normalmente cerrada (NC)"),
                    Choice::new("na", "Normalmente abierta (NA)"),
                ],
            )
            .selected(pick(w.form.normally_open))
            .on_change(move |v, _, cx| {
                let v = match v.as_ref() {
                    "na" => Some(true),
                    "nc" => Some(false),
                    _ => None,
                };
                this.update(cx, |w, cx| {
                    w.form.normally_open = v;
                    cx.notify();
                })
            })
            .into_any_element(),
        );
    }
    out.extend(
        FIELDS
            .iter()
            .filter(|(_, field, _, _)| Design::applies(class, field))
            .map(|(key, _, label, help)| sheet::text(w, key, label, help).into_any_element()),
    );
    out.push(div().h_1().into_any_element());
    out
}
