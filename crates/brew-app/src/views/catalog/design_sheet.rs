//! Ficha de diseño de un tipo de equipo: solo los datos que aplican a su clase ISO 14224
//! (volumen y presión para recipientes, DN y Kv para válvulas, tensión e IP para eléctricos…).

use brew_core::catalog::Design;
use brew_core::{EquipmentClass, EquipmentKind};
use ely_gpui_component::forms::{Choice, Select, Switch};
use gpui::{App, Div, Entity, IntoElement, ParentElement, Styled};

use crate::app::PlantWindow;
use crate::views::form::{self, Field, field};

/// Cada dato con el campo de `Design` que lo valida y la norma en la ayuda.
const FIELDS: [Field; 14] = [
    Field::new("dis-volumen", "nominal_l", "Volumen nominal")
        .unit("L")
        .help("Capacidad útil del recipiente"),
    Field::new("dis-presion", "design_pressure_pa", "Presión de diseño")
        .unit("kPa man.")
        .help("0 si es atmosférico"),
    Field::new("dis-temperatura", "design_temp_c", "Temperatura de diseño")
        .unit("°C")
        .help("Máxima de operación segura"),
    Field::new("dis-material", "", "Material")
        .help("Designación EN 10088, por ejemplo 1.4301 (AISI 304)"),
    Field::new("dis-valvula", "", "Tipo de válvula").help("Bola, mariposa, solenoide, retención"),
    Field::new("dis-actuador", "", "Actuador").help("Manual, neumático o eléctrico"),
    Field::new("dis-dn", "dn", "Diámetro nominal DN").help("ISO 6708"),
    Field::new("dis-kv", "kv", "Kv")
        .unit("m³/h")
        .help("Caudal de agua con 1 bar de caída, IEC 60534-2-3"),
    Field::new("dis-caudal", "rated_flow_lps", "Caudal nominal")
        .unit("L/s")
        .help("Punto de diseño, ISO 9906"),
    Field::new("dis-altura", "rated_head_m", "Altura nominal")
        .unit("m")
        .help("Punto de diseño, ISO 9906"),
    Field::new("dis-npsh", "npsh_required_m", "NPSH requerido")
        .unit("m")
        .help("En el punto de diseño, ISO 9906; vacío usa 2 m"),
    Field::new("dis-tension", "voltage_v", "Tensión")
        .unit("V")
        .help("Tensión de placa, IEC 60038"),
    Field::new("dis-fases", "phases", "Fases").help("1 o 3"),
    Field::new("dis-ip", "ip", "Grado de protección").help("IEC 60529, por ejemplo IP55"),
];

/// Campo de `Design` que valida cada clave del formulario (el de `applies`).
fn design_field(key: &str) -> &'static str {
    match key {
        "dis-material" => "material",
        "dis-valvula" => "valve_type",
        "dis-actuador" => "actuator",
        _ => FIELDS
            .iter()
            .find(|f| f.key == key)
            .map_or("", |f| f.domain),
    }
}

pub fn design_sheet(
    w: &PlantWindow,
    model: EquipmentKind,
    problems: &[(&str, String)],
    this: &Entity<PlantWindow>,
    cx: &App,
) -> Div {
    let class: EquipmentClass = model.class();
    let mut switches = gpui::div().flex().flex_wrap().gap_4();
    if Design::applies(class, "jacketed") {
        let this = this.clone();
        switches = switches.child(
            Switch::new("dis-camisa", w.form.jacketed)
                .label("Con camisa de enfriamiento o calentamiento")
                .on_change(move |v, _, cx| {
                    this.update(cx, |w, cx| {
                        w.form.jacketed = v;
                        cx.notify();
                    })
                }),
        );
    }
    if Design::applies(class, "normally_open") {
        let this = this.clone();
        let pick = match w.form.normally_open {
            Some(true) => "na",
            Some(false) => "nc",
            None => "-",
        };
        switches = switches.child(
            Select::new(
                "dis-posicion",
                [
                    Choice::new("-", "Posición sin energía: sin dato"),
                    Choice::new("nc", "Normalmente cerrada (NC)"),
                    Choice::new("na", "Normalmente abierta (NA)"),
                ],
            )
            .selected(pick)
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
            }),
        );
    }
    let grid = form::grid("dis-campos").children(
        FIELDS
            .iter()
            .filter(|f| Design::applies(class, design_field(f.key)))
            .map(|f| field(w, f, None, problems, cx)),
    );
    form::section(
        "Ficha de diseño",
        &format!(
            "Clase {} · {} (ISO 14224). Solo se piden los datos de esta clase.",
            class.label(),
            class.group().label()
        ),
        cx,
    )
    .child(switches)
    .child(grid.into_any_element())
}
