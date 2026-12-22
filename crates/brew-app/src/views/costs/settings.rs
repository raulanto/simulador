//! Configuración de costos por secciones plegables: moneda, energía, mano de obra, recursos,
//! materiales, servicios, indirectos, y merma y entidades.

use brew_core::Plant;
use brew_core::cost::{CostSettings, Every, Labor, Overhead, ResourceRate, Service, StandardCost};
use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::{Choice, Select, Switch},
    layout::{Accordion, AccordionItem},
    primitives::IconName,
};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};

use super::fields::{rate, remove, row, text};
use crate::app::PlantWindow;
use crate::views::form;

fn add(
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

fn hours(list: &[(u8, u8)]) -> String {
    list.iter()
        .map(|(a, b)| format!("{a}-{b}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// «6-18, 22-24» → horarios; lo que no se lee se ignora.
fn read_hours(t: &str) -> Vec<(u8, u8)> {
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

fn labor(
    c: &CostSettings,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .children(c.labor.iter().enumerate().map(|(i, l)| {
            row(cx)
                .child(text(
                    format!("cos-rol-{i}"),
                    "Turno o rol",
                    &l.role,
                    this,
                    move |c, t| {
                        if let Some(x) = c.labor.get_mut(i) {
                            x.role = t
                        }
                    },
                ))
                .child(rate(
                    format!("cos-ops-{i}"),
                    "Operadores",
                    "",
                    "Cuántas personas a la vez.",
                    &l.operators,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.labor.get_mut(i) {
                            x.operators = r
                        }
                    },
                ))
                .child(rate(
                    format!("cos-hora-{i}"),
                    "Costo por hora",
                    "/h",
                    "Salario por hora de una persona.",
                    &l.per_hour,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.labor.get_mut(i) {
                            x.per_hour = r
                        }
                    },
                ))
                .child(rate(
                    format!("cos-recargo-{i}"),
                    "Recargo",
                    "%",
                    "Prestaciones e impuestos sobre el salario.",
                    &l.surcharge_pct,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.labor.get_mut(i) {
                            x.surcharge_pct = r
                        }
                    },
                ))
                .child(remove(format!("cos-rol-quitar-{i}"), this, move |c| {
                    if i < c.labor.len() {
                        c.labor.remove(i);
                    }
                }))
        }))
        .child(add("cos-rol-mas", "Turno o rol", can, this, |c| {
            c.labor.push(Labor {
                role: format!("Turno {}", c.labor.len() + 1),
                operators: 1.0.into(),
                ..Labor::default()
            })
        }))
        .into_any_element()
}

fn resource_row(
    i: Option<usize>,
    r: &ResourceRate,
    name: &str,
    plant: &Plant,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let key = i.map_or("def".to_string(), |i| i.to_string());
    fn set(c: &mut CostSettings, i: Option<usize>) -> Option<&mut ResourceRate> {
        match i {
            Some(i) => c.resources.get_mut(i),
            None => Some(&mut c.default_resource),
        }
    }
    row(cx)
        .child(
            div()
                .min_w(gpui::px(140.0))
                .text_sm()
                .child(name.to_string()),
        )
        .child(rate(
            format!("cos-ocupado-{key}"),
            "Ocupado",
            "/h",
            "Por hora encendido (equipo) o atendiendo (paso «Proceso»).",
            &r.busy_per_h,
            plant,
            this,
            move |c, x| {
                if let Some(r) = set(c, i) {
                    r.busy_per_h = x
                }
            },
        ))
        .child(rate(
            format!("cos-ocioso-{key}"),
            "Ocioso",
            "/h",
            "Por hora sin usar: apagado, en falla o esperando.",
            &r.idle_per_h,
            plant,
            this,
            move |c, x| {
                if let Some(r) = set(c, i) {
                    r.idle_per_h = x
                }
            },
        ))
        .child(rate(
            format!("cos-uso-{key}"),
            "Por uso",
            "",
            "Cada arranque del equipo o cada entidad atendida.",
            &r.per_use,
            plant,
            this,
            move |c, x| {
                if let Some(r) = set(c, i) {
                    r.per_use = x
                }
            },
        ))
        .children(i.map(|i| {
            remove(format!("cos-rec-quitar-{i}"), this, move |c| {
                if i < c.resources.len() {
                    c.resources.remove(i);
                }
            })
        }))
        .into_any_element()
}

fn resources(
    c: &CostSettings,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let p = &plant.project;
    let name = |id: &brew_core::ElementId| {
        p.equipment(id)
            .map(|e| e.tag.clone())
            .or_else(|| {
                p.sequences
                    .iter()
                    .flat_map(|s| &s.steps)
                    .find(|s| &s.id == id)
                    .map(|s| s.label.clone())
            })
            .unwrap_or_else(|| id.0.clone())
    };
    let mut choices: Vec<Choice> = p
        .equipment
        .iter()
        .filter(|e| !c.resources.iter().any(|r| r.resource_id == e.id))
        .map(|e| Choice::new(e.id.0.clone(), e.tag.clone()))
        .collect();
    choices.extend(
        p.sequences
            .iter()
            .flat_map(|s| &s.steps)
            .filter(|s| s.kind == brew_core::sequence::StepKind::Module)
            .filter(|s| !c.resources.iter().any(|r| r.resource_id == s.id))
            .map(|s| Choice::new(s.id.0.clone(), format!("{} (paso)", s.label))),
    );
    let pick = {
        let this = this.clone();
        form::select(
            "cos-rec-nuevo",
            choices,
            Some("+ Tarifas propias de un recurso…"),
            "Todos tienen tarifas propias",
        )
        .disabled(!can)
        .on_change(move |v, _, cx| {
            let id = brew_core::ElementId::new(v.to_string());
            this.update(cx, |w, cx| {
                w.cost_edit(|c| {
                    let base = c.default_resource.clone();
                    c.resources.push(ResourceRate {
                        resource_id: id,
                        ..base
                    })
                });
                cx.notify();
            })
        })
    };
    div()
        .flex()
        .flex_col()
        .child(resource_row(
            None,
            &c.default_resource,
            "Los demás",
            plant,
            this,
            cx,
        ))
        .children(
            c.resources
                .iter()
                .enumerate()
                .map(|(i, r)| resource_row(Some(i), r, &name(&r.resource_id), plant, this, cx)),
        )
        .child(div().pt_2().max_w(gpui::px(360.0)).child(pick))
        .into_any_element()
}

fn materials(
    c: &CostSettings,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    let inv = &plant.project.inventory;
    let choices: Vec<Choice> = inv
        .materials
        .iter()
        .filter(|m| !c.materials.iter().any(|s| s.material_id == m.id))
        .map(|m| Choice::new(m.id.0.clone(), m.name.clone()))
        .collect();
    let pick = {
        let this = this.clone();
        form::select(
            "cos-mat-nuevo",
            choices,
            Some("+ Costo estándar de un material…"),
            "Todos tienen costo estándar",
        )
        .disabled(!can)
        .on_change(move |v, _, cx| {
            let id = brew_core::ElementId::new(v.to_string());
            this.update(cx, |w, cx| {
                w.cost_edit(|c| {
                    c.materials.push(StandardCost {
                        material_id: id,
                        ..StandardCost::default()
                    })
                });
                cx.notify();
            })
        })
    };
    div()
        .flex()
        .flex_col()
        .children(c.materials.iter().enumerate().map(|(i, m)| {
            let (name, unit) = inv
                .material(&m.material_id)
                .map_or((m.material_id.0.clone(), ""), |x| {
                    (x.name.clone(), x.unit.symbol())
                });
            row(cx)
                .child(div().min_w(gpui::px(180.0)).text_sm().child(name))
                .child(rate(
                    format!("cos-mat-{i}"),
                    "Costo estándar",
                    &format!("/{unit}"),
                    "Se usa cuando el lote no trae precio de la factura.",
                    &m.per_unit,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.materials.get_mut(i) {
                            x.per_unit = r
                        }
                    },
                ))
                .child(remove(format!("cos-mat-quitar-{i}"), this, move |c| {
                    if i < c.materials.len() {
                        c.materials.remove(i);
                    }
                }))
        }))
        .child(div().pt_2().max_w(gpui::px(360.0)).child(pick))
        .into_any_element()
}

fn services(
    c: &CostSettings,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .children(c.services.iter().enumerate().map(|(i, s)| {
            row(cx)
                .child(text(
                    format!("cos-srv-{i}"),
                    "Servicio",
                    &s.name,
                    this,
                    move |c, t| {
                        if let Some(x) = c.services.get_mut(i) {
                            x.name = t
                        }
                    },
                ))
                .child(text(
                    format!("cos-srv-u-{i}"),
                    "Unidad",
                    &s.unit,
                    this,
                    move |c, t| {
                        if let Some(x) = c.services.get_mut(i) {
                            x.unit = t
                        }
                    },
                ))
                .child(rate(
                    format!("cos-srv-p-{i}"),
                    "Precio",
                    &format!("/{}", s.unit),
                    "Por unidad del servicio.",
                    &s.price,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.services.get_mut(i) {
                            x.price = r
                        }
                    },
                ))
                .child(rate(
                    format!("cos-srv-l-{i}"),
                    "Por lote",
                    &s.unit,
                    "Cantidad que usa cada lote.",
                    &s.per_batch,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.services.get_mut(i) {
                            x.per_batch = r
                        }
                    },
                ))
                .child(rate(
                    format!("cos-srv-h-{i}"),
                    "Por hora",
                    &s.unit,
                    "Cantidad por hora de operación.",
                    &s.per_hour,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.services.get_mut(i) {
                            x.per_hour = r
                        }
                    },
                ))
                .child(remove(format!("cos-srv-quitar-{i}"), this, move |c| {
                    if i < c.services.len() {
                        c.services.remove(i);
                    }
                }))
        }))
        .child(add("cos-srv-mas", "Servicio", can, this, |c| {
            c.services.push(Service {
                name: "Agua".into(),
                unit: "L".into(),
                ..Service::default()
            })
        }))
        .into_any_element()
}

fn overheads(
    c: &CostSettings,
    plant: &Plant,
    can: bool,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .children(c.overheads.iter().enumerate().map(|(i, o)| {
            let every = {
                let this = this.clone();
                Select::new(
                    format!("cos-ind-cada-{i}"),
                    Every::ALL.map(|e| Choice::new(format!("{e:?}"), e.label())),
                )
                .selected(format!("{:?}", o.every))
                .on_change(move |v, _, cx| {
                    let every = Every::ALL
                        .into_iter()
                        .find(|e| format!("{e:?}") == v.as_ref())
                        .unwrap_or_default();
                    this.update(cx, |w, cx| {
                        w.cost_edit(|c| {
                            if let Some(x) = c.overheads.get_mut(i) {
                                x.every = every
                            }
                        });
                        cx.notify();
                    })
                })
            };
            row(cx)
                .child(text(
                    format!("cos-ind-{i}"),
                    "Concepto",
                    &o.name,
                    this,
                    move |c, t| {
                        if let Some(x) = c.overheads.get_mut(i) {
                            x.name = t
                        }
                    },
                ))
                .child(rate(
                    format!("cos-ind-m-{i}"),
                    "Monto",
                    "",
                    "Renta, depreciación o seguro; se prorratea por las horas que se costean.",
                    &o.amount,
                    plant,
                    this,
                    move |c, r| {
                        if let Some(x) = c.overheads.get_mut(i) {
                            x.amount = r
                        }
                    },
                ))
                .child(div().min_w(gpui::px(130.0)).child(every))
                .child(remove(format!("cos-ind-quitar-{i}"), this, move |c| {
                    if i < c.overheads.len() {
                        c.overheads.remove(i);
                    }
                }))
        }))
        .child(add("cos-ind-mas", "Indirecto", can, this, |c| {
            c.overheads.push(Overhead {
                name: "Renta".into(),
                ..Overhead::default()
            })
        }))
        .into_any_element()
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
    Accordion::new("costos-tarifas")
        .multiple()
        .item(
            AccordionItem::new(format!("Moneda · {}", c.currency.code)).child(general(c, this, cx)),
        )
        .item(AccordionItem::new("Energía").child(energy(c, plant, this, cx)))
        .item(
            AccordionItem::new(format!("Mano de obra{}", n(c.labor.len())))
                .child(labor(c, plant, can, this, cx)),
        )
        .item(
            AccordionItem::new(format!("Recursos y equipos{}", n(c.resources.len())))
                .child(resources(c, plant, can, this, cx)),
        )
        .item(
            AccordionItem::new(format!("Materiales{}", n(c.materials.len())))
                .child(materials(c, plant, can, this, cx)),
        )
        .item(
            AccordionItem::new(format!("Agua y servicios{}", n(c.services.len())))
                .child(services(c, plant, can, this, cx)),
        )
        .item(
            AccordionItem::new(format!("Indirectos{}", n(c.overheads.len())))
                .child(overheads(c, plant, can, this, cx)),
        )
        .item(
            AccordionItem::new("Merma, entidades y mantenimiento")
                .child(others(c, plant, this, cx)),
        )
        .into_any_element()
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
