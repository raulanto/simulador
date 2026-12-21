//! Secciones de simulación de «Sensor <tag>» (modo prueba): señal y perfil, ruido y deriva,
//! muestreo y red con la calidad que ve el receptor, y la última muestra en JSON, CSV y
//! registros Modbus.

use brew_core::{Permission, Plant, Sensor};
use brew_io::wire::{self, modbus};
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::sensor_sim::*;
use crate::views::form::{self, Field, field};

const SIGNAL: [Field; 2] = [
    Field::new(SIM_PROFILE, "", "Perfil de prueba").help(
        "Reemplaza al proceso: constante V · rampa DESDE POR_S · seno MEDIA AMP PERIODO_S · \
         escalon ANTES DESPUES SEG · diario MEDIA AMP (mín. 6:00, máx. 18:00). Vacío: lee la planta.",
    ),
    Field::new(SIM_FORCED, "", "Valor forzado")
        .help("Sale tal cual, sin filtro ni ruido. Vacío: sin forzar."),
];

const NOISE: [Field; 4] = [
    Field::new(SIM_NOISE, "", "Ruido (σ)")
        .help("Gaussiano, recortado en ±2σ; con instrumento, al menos su exactitud/2"),
    Field::new(SIM_DRIFT, "", "Deriva por uso").help("Por hora; calibrar la pone en cero"),
    Field::new(SIM_SPIKE_P, "", "Picos: probabilidad")
        .help("Con la falla «Picos», por muestra (0–1)"),
    Field::new(SIM_SPIKE_SIZE, "", "Picos: tamaño").help("Fracción del rango (0,25 = un cuarto)"),
];

const NET: [Field; 4] = [
    Field::new(SIM_PERIOD, "", "Periodo de muestreo")
        .unit("s")
        .help("Una lectura cada tanto, independiente del paso del motor (muestreo y retención)"),
    Field::new(SIM_LATENCY, "", "Latencia").unit("ms"),
    Field::new(SIM_JITTER, "", "Jitter")
        .unit("ms")
        .help("Variación uniforme ± de la latencia; mayor que el periodo, desordena"),
    Field::new(SIM_LOSS, "", "Pérdida").help("Fracción de muestras que no llegan (0–1)"),
];

fn grid(
    id: &'static str,
    fields: &[Field],
    unit: &str,
    w: &PlantWindow,
    cx: &App,
) -> impl IntoElement {
    form::grid(id).children(fields.iter().map(|f| {
        let u = match f.key {
            SIM_FORCED | SIM_NOISE => Some(unit.to_string()),
            SIM_DRIFT => Some(format!("{unit}/h")),
            _ => None,
        };
        field(w, f, u, &[], cx)
    }))
}

pub fn sections(w: &PlantWindow, plant: &Plant, s: &Sensor, cx: &App) -> Vec<AnyElement> {
    let unit = s.unit.symbol();
    let note = if plant.can(&w.user, Permission::EditRules) {
        "Modo prueba. «Aplicar simulación» abajo; se puede deshacer y queda en la bitácora. \
         También desde la consola: «sensor TAG forzar 78», «sensor TAG perfil seno 60 5 600»."
    } else {
        "Cambiarla pide el permiso «Editar reglas»."
    };
    let signal = form::section("Señal y perfil de prueba", note, cx)
        .child(form::fact(
            "Rango de medición",
            format!(
                "{} a {} {unit} (LRV–URV): fuera de él satura; 4–20 mA según NAMUR NE 43",
                s.range.min, s.range.max
            ),
            cx,
        ))
        .child(form::fact(
            "Resolución",
            format!("{} {unit} por paso", s.resolution),
            cx,
        ))
        .child(grid("sim-senal", &SIGNAL, unit, w, cx));
    let noise = form::section(
        "Ruido, deriva y picos",
        "Las fallas (congelado, picos, sin comunicación, batería baja…) están en «Operación».",
        cx,
    )
    .child(grid("sim-ruido", &NOISE, unit, w, cx));
    let track = w.sim.driver.track(&s.id);
    let now = w.sim.driver.now_ms();
    let quality = track.map_or("sin datos todavía".into(), |t| t.quality(now, s.period_s));
    let net = form::section(
        "Muestreo y red",
        "Cada muestra lleva marca UTC (ISO 8601) y secuencia; el receptor la ordena y cuenta.",
        cx,
    )
    .child(form::fact("Calidad en el receptor", quality, cx))
    .child(form::fact(
        "En camino",
        format!("{} muestras en la red simulada", w.sim.driver.in_flight()),
        cx,
    ))
    .child(grid("sim-red", &NET, unit, w, cx));
    let last = track.and_then(|t| t.last.as_ref());
    let out = form::section(
        "Salida y protocolo",
        "La última muestra recibida, tal como la manda un transmisor. Sin puertos de red: \
         transporte en proceso y a archivo.",
        cx,
    )
    .children(last.map(|l| {
        let regs = modbus::registers(l);
        div()
            .flex()
            .flex_col()
            .gap_1()
            .text_xs()
            .child(form::fact("JSON", wire::json(l), cx))
            .child(form::fact("CSV", wire::csv(l), cx))
            .child(form::fact(
                "Modbus TCP (FC 16, float32 big-endian)",
                modbus::hex(&modbus::frame(1, 1, 0, &regs)),
                cx,
            ))
    }));
    vec![
        signal.into_any_element(),
        noise.into_any_element(),
        net.into_any_element(),
        out.into_any_element(),
    ]
}
