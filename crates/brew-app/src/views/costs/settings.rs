//! Configuración de costos por secciones plegables: moneda, energía, mano de obra, recursos,
//! materiales, servicios, indirectos, y merma y entidades.

use brew_core::Plant;
use brew_core::cost::CostSettings;
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::Switch,
    layout::Accordion,
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::fields::{rate, row, text};
use crate::app::PlantWindow;
use crate::app::config_mode::{self, CostPart};
use crate::views::result_tabs;

pub(super) fn add(
    id: &'static str,
    label: &'static str,
    can: bool,
    this: &Entity<PlantWindow>,
    f: fn(&mut CostSettings),
) -> AnyElement {
    let this = this.clone();
    Button::new(id, label)
        .icon(IconName::Plus)
        .variant(ButtonVariant::Ghost)
        .disabled(!can)
        .on_click(move |_, _, cx| {
            this.update(cx, |w, cx| {
                w.cost_edit(f);
                cx.notify();
            })
        })
        .into_any_element()
}

pub(super) fn hours(list: &[(u8, u8)]) -> String {
    list.iter()
        .map(|(a, b)| format!("{a}-{b}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// «6-18, 22-24» → horarios; lo que no se lee se ignora.
pub(super) fn read_hours(t: &str) -> Vec<(u8, u8)> {
    t.split([',', ';'])
        .filter_map(|p| {
            let (a, b) = p.trim().split_once('-')?;
            Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
        })
        .collect()
}

fn general(c: &CostSettings, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    row(cx)
        .child(text(
            "cos-moneda".into(),
            "Moneda (ISO 4217)",
            &c.currency.code,
            this,
            |c, t| c.currency.code = t.to_uppercase(),
        ))
        .child(text(
            "cos-simbolo".into(),
            "Símbolo",
            &c.currency.symbol,
            this,
            |c, t| c.currency.symbol = t,
        ))
        .child(text(
            "cos-decimales".into(),
            "Decimales",
            &c.currency.decimals.to_string(),
            this,
            |c, t| c.currency.decimals = t.parse().unwrap_or(c.currency.decimals).min(6),
        ))
        .child(text(
            "cos-nota".into(),
            "Nota visible",
            &c.note,
            this,
            |c, t| c.note = t,
        ))
        .into_any_element()
}

fn energy(c: &CostSettings, plant: &Plant, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    let e = &c.energy;
    let by_period = {
        let this = this.clone();
        Switch::new("cos-horario", e.by_period)
            .label("Tarifa por horario (punta, intermedia y base)")
            .on_change(move |v, _, cx| {
                this.update(cx, |w, cx| {
                    w.cost_edit(|c| c.energy.by_period = v);
                    cx.notify();
                })
            })
    };
    let mut out = div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            row(cx)
                .child(rate("cos-kwh".into(), if e.by_period { "Base" } else { "Por kWh" }, "/kWh", "Lo que cobra el suministrador por kWh; el consumo sale de la potencia de los equipos encendidos.", &e.per_kwh, plant, this, |c, r| c.energy.per_kwh = r))
                .child(rate("cos-demanda".into(), "Cargo por demanda", "/kW al mes", "Por kW de la demanda máxima del mes; se prorratea por las horas de la corrida (730 h al mes).", &e.demand_per_kw, plant, this, |c, r| c.energy.demand_per_kw = r)),
        )
        .child(by_period);
    if e.by_period {
        out = out.child(
            row(cx)
                .child(rate(
                    "cos-intermedia".into(),
                    "Intermedia",
                    "/kWh",
                    "Tarifa del periodo intermedio.",
                    &e.mid_per_kwh,
                    plant,
                    this,
                    |c, r| c.energy.mid_per_kwh = r,
                ))
                .child(rate(
                    "cos-punta".into(),
                    "Punta",
                    "/kWh",
                    "Tarifa del periodo de punta.",
                    &e.peak_per_kwh,
                    plant,
                    this,
                    |c, r| c.energy.peak_per_kwh = r,
                ))
                .child(text(
                    "cos-h-intermedia".into(),
                    "Horas intermedia",
                    &hours(&e.mid_hours),
                    this,
                    |c, t| c.energy.mid_hours = read_hours(&t),
                ))
                .child(text(
                    "cos-h-punta".into(),
                    "Horas punta",
                    &hours(&e.peak_hours),
                    this,
                    |c, t| c.energy.peak_hours = read_hours(&t),
                ))
                .child(text(
                    "cos-h-inicio".into(),
                    "Hora de inicio de la simulación",
                    &crate::views::format::number(e.start_hour),
                    this,
                    |c, t| {
                        c.energy.start_hour =
                            t.replace(',', ".").parse().unwrap_or(c.energy.start_hour)
                    },
                )),
        );
    }
    out.into_any_element()
}

fn others(c: &CostSettings, plant: &Plant, this: &Entity<PlantWindow>, cx: &App) -> AnyElement {
    row(cx)
        .child(rate("cos-merma".into(), "Merma", "%", "Sobre el costo de los materiales; las mermas registradas en el almacén se suman aparte.", &c.scrap_pct, plant, this, |c, r| c.scrap_pct = r))
        .child(rate("cos-espera".into(), "Espera de entidades", "/h", "Por hora que una entidad pasa en cola (Arena).", &c.wait_per_h, plant, this, |c, r| c.wait_per_h = r))
        .child(rate("cos-entidad".into(), "Entidad en el sistema", "/h", "Por hora de entidad; se reparte en valor agregado y sin valor según la clase de tiempo de cada paso.", &c.entity_per_h, plant, this, |c, r| c.entity_per_h = r))
        .child(rate("cos-tecnico".into(), "Hora de técnico", "/h", "Reparaciones y preventivos de «Mantenimiento y turnos».", &c.technician_per_h, plant, this, |c, r| c.technician_per_h = r))
        .child(rate("cos-falla".into(), "Refacciones por falla", "", "Partes y servicio externo de cada falla.", &c.per_failure, plant, this, |c, r| c.per_failure = r))
        .into_any_element()
}

pub(super) fn settings(
    plant: &Plant,
    can: bool,
    advanced: bool,
    first: Option<CostPart>,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let c = &plant.project.costs;
    let n = |k: usize| {
        if k == 0 {
            String::new()
        } else {
            format!(" · {k}")
        }
    };
    let shown = config_mode::shown(advanced, first);
    // El id cambia con lo que se ve: el acordeón recuerda qué está abierto por posición.
    let id = format!("costos-tarifas-{advanced}-{first:?}");
    let mut acc = Accordion::new(id).multiple();
    if first.is_some() {
        acc = acc.first_open();
    }
    for part in shown {
        let (title, body) = match part {
            CostPart::Currency => (
                format!("Moneda · {}", c.currency.code),
                general(c, this, cx),
            ),
            CostPart::Energy => ("Energía".into(), energy(c, plant, this, cx)),
            CostPart::Labor => (
                format!("Mano de obra{}", n(c.labor.len())),
                super::labor::labor(c, plant, can, this, cx),
            ),
            CostPart::Resources => (
                format!("Recursos y equipos{}", n(c.resources.len())),
                super::labor::resources(c, plant, can, this, cx),
            ),
            CostPart::Materials => (
                format!("Materiales{}", n(c.materials.len())),
                super::lists::materials(c, plant, can, this, cx),
            ),
            CostPart::Services => (
                format!("Agua y servicios{}", n(c.services.len())),
                super::lists::services(c, plant, can, this, cx),
            ),
            CostPart::Overheads => (
                format!("Indirectos{}", n(c.overheads.len())),
                super::lists::overheads(c, plant, can, this, cx),
            ),
            CostPart::Others => (
                "Merma, entidades y mantenimiento".into(),
                others(c, plant, this, cx),
            ),
        };
        acc = acc.item(result_tabs::item(part, title, body, cx));
    }
    acc.into_any_element()
}

/// Nombre corto de cada sección, para el aviso de ajustes avanzados activos.
pub(super) fn label(p: CostPart) -> &'static str {
    match p {
        CostPart::Currency => "Moneda",
        CostPart::Energy => "Energía",
        CostPart::Labor => "Mano de obra",
        CostPart::Resources => "Recursos y equipos",
        CostPart::Materials => "Materiales",
        CostPart::Services => "Agua y servicios",
        CostPart::Overheads => "Indirectos",
        CostPart::Others => "Merma, entidades y mantenimiento",
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_hour_ranges() {
        assert_eq!(super::read_hours("6-18, 22-24"), vec![(6, 18), (22, 24)]);
        assert_eq!(super::read_hours("x; 18-22"), vec![(18, 22)]);
        assert_eq!(super::hours(&[(6, 18)]), "6-18");
    }
}
