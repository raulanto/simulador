//! «Sensor <tag>»: identificación ISA-5.1 y montaje, ficha del instrumento, lectura grande con
//! la corriente del lazo (NE 43) y el estado NE 107, calidad de la lectura, tendencia con
//! líneas de alarma y estadística, alarmas con su estado y botón de reconocer, interbloqueos y
//! secuencias que lo usan, calibración, simulación del instrumento (`sensor_sim.rs`) y su
//! bitácora. Las acciones de operación (unidad, lugar
//! de lectura, simular falla y modo de cada alarma) son las del inspector.

use brew_core::catalog::isa;
use brew_core::{Permission, Plant};
use ely_gpui_component::{
    buttons::ButtonVariant,
    data_display::{Badge, Tone},
    theme::ActiveTheme,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div, px};

use super::sensor_parts::{alarms, mount, quality, trend, usage};
use crate::app::PlantWindow;
use crate::app::rules_form::{CAL_GAIN, CAL_OFFSET};
use crate::views::console::{Which, console};
use crate::views::form::{self, Field, Submit, field};
use crate::views::inspector::{normalized, sensor_detail};
use crate::views::readout;

pub fn sensor_sheet(
    w: &PlantWindow,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let Some(s) = w
        .form
        .rules
        .view
        .as_ref()
        .and_then(|id| plant.project.sensor(id))
    else {
        return div()
            .p_4()
            .child("El sensor ya no existe.")
            .into_any_element();
    };
    let colors = &cx.theme().colors;
    let letters: String = s.tag.chars().take_while(char::is_ascii_uppercase).collect();
    let id = form::section("Identificación y montaje", "", cx)
        .child(form::fact("Tag ISA-5.1", s.tag.clone(), cx))
        .child(form::fact(
            "Función",
            format!(
                "{} de {}",
                isa::describe(letters.get(1..).unwrap_or_default()),
                s.kind.label().to_lowercase()
            ),
            cx,
        ))
        .child(form::fact("Montaje", mount(plant, s), cx))
        .child(form::fact("Se lee en", s.location.label().into(), cx));
    let sheet = form::section("Instrumento", "Ficha del catálogo con su norma.", cx).children(
        normalized(plant, s)
            .into_iter()
            .map(|l| div().text_sm().child(l)),
    );
    let d = plant.diagnosis(&s.id);
    let (reliable, why) = quality(plant, s);
    let reading = form::section("Lectura", "", cx)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_end()
                .gap_4()
                .child(
                    div()
                        .text_3xl()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(readout::reading(plant, s)),
                )
                .child(div().text_sm().text_color(colors.fg_muted).child(
                    d.ma.map_or("lazo: —".to_string(), |ma| {
                        format!("lazo {ma:.2} mA (NE 43)")
                    }),
                )),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .text_sm()
                .child(
                    Badge::new(format!("NE 107 {} · {}", d.status.code(), d.status.label()))
                        .tone(crate::theme::severity_tone(d.status.severity())),
                )
                .child(
                    Badge::new(if reliable {
                        "Lectura confiable"
                    } else {
                        "Lectura no confiable"
                    })
                    .tone(if reliable {
                        Tone::Success
                    } else {
                        Tone::Danger
                    }),
                )
                .child(div().text_color(colors.fg_muted).child(why)),
        );
    let actions = form::section(
        "Operación",
        "Unidad, lugar de lectura, falla simulada (modo prueba) y modo de cada alarma.",
        cx,
    )
    .child(sensor_detail::detail(w, plant, s, this, cx));
    let can_cal = plant.can(&w.user, Permission::EditRules);
    let last = s
        .calibration
        .as_ref()
        .map_or("Sin calibración registrada".to_string(), |c| {
            format!(
                "{} por {} · offset {} → {} · ganancia {} → {}",
                c.at.strftime("%Y-%m-%d %H:%M"),
                c.by.as_ref().map_or("—", |u| u.0.as_str()),
                c.from.0,
                c.to.0,
                c.from.1,
                c.to.1
            )
        });
    let unit = s.unit.symbol().to_string();
    let cal_fields = [
        Field::new(CAL_OFFSET, "", "Offset")
            .help("Se suma a la lectura cruda, en la unidad SI del sensor"),
        Field::new(CAL_GAIN, "", "Ganancia").help("Multiplica la lectura cruda; mayor que 0"),
    ];
    let calibration = form::section(
        "Calibración",
        "Queda en la bitácora con fecha, usuario y valores antes y después.",
        cx,
    )
    .child(form::fact("Última", last, cx))
    .child(
        form::grid("sensor-calibrar").children(cal_fields.iter().enumerate().map(|(i, f)| {
            let u = if i == 0 { Some(unit.clone()) } else { None };
            field(w, f, u, &[], cx)
        })),
    );
    let log = form::section("Bitácora del sensor", "", cx).child(
        div().h(px(260.0)).flex().flex_col().child(console(
            Which::Element,
            "Eventos del sensor",
            w.element_log,
            plant,
            w.older_log()
                .iter()
                .filter(|x| x.source_id == s.id)
                .chain(plant.log().for_source(&s.id)),
            this.clone(),
            cx,
        )),
    );
    let mut body = vec![
        id.into_any_element(),
        sheet.into_any_element(),
        reading.into_any_element(),
        trend(w, plant, s, cx),
        alarms(plant, s, this, cx),
        usage(plant, s, this, cx),
        actions.into_any_element(),
        calibration.into_any_element(),
    ];
    body.extend(super::sensor_sim::sections(w, plant, s, cx));
    body.push(log.into_any_element());
    form::sheet(
        "hoja-sensor",
        format!("Sensor {}", s.tag),
        "Estado del instrumento en vivo",
        body,
        Submit {
            label: "Calibrar",
            run: |w, cx| w.calibrate(cx),
            allowed: can_cal,
            blocked: (!can_cal).then(|| "Calibrar pide el permiso «Editar reglas».".into()),
            notice: w.status.clone(),
            extra: vec![
                ("Editar alarmas", ButtonVariant::Outline, true, |w, cx| {
                    if let Some(id) = w.form.rules.view.clone() {
                        w.open_alarms(id, cx);
                    }
                }),
                (
                    "Aplicar simulación",
                    ButtonVariant::Outline,
                    can_cal,
                    |w, cx| w.apply_sensor_sim(cx),
                ),
            ],
        },
        this,
        cx,
    )
}
