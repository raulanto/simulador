//! Costeo de punta a punta: el desglose suma el total, los fijos se prorratean, un recurso
//! apagado solo cuesta su ocio, los materiales se valorizan por el lote que salió (FEFO o FIFO)
//! y las fórmulas leen costos y tarifas sin dar vueltas.

use jiff::Timestamp;
use jiff::civil::date;

use super::*;
use crate::command::Command;
use crate::equipment::EquipmentState;
use crate::id::ElementId;
use crate::plant::Plant;
use crate::production::BatchCommand;
use crate::settings::PickPolicy;
use crate::stage::Stage;
use crate::test_support::{stock, store_project, user};

const T0: Timestamp = Timestamp::UNIX_EPOCH;

fn plant(costs: CostSettings) -> Plant {
    let mut p = store_project();
    p.costs = costs;
    p.equipment[0].power_w = Some(1000.0);
    Plant::new(p, T0).unwrap_or_else(|e| panic!("{e}"))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn breakdown_adds_up_prorates_and_idle_only_costs_idle() {
    let mut p = plant(CostSettings {
        energy: Energy {
            per_kwh: 3.0.into(),
            ..Energy::default()
        },
        labor: vec![Labor {
            role: "Cervecero".into(),
            operators: 2.0.into(),
            per_hour: 100.0.into(),
            surcharge_pct: 50.0.into(),
        }],
        overheads: vec![Overhead {
            name: "Renta".into(),
            amount: 730.0.into(),
            every: Every::Month,
        }],
        default_resource: ResourceRate {
            busy_per_h: 50.0.into(),
            idle_per_h: 10.0.into(),
            ..ResourceRate::default()
        },
        ..CostSettings::default()
    });
    p.project.equipment[0].state = EquipmentState::On;
    for _ in 0..60 {
        p.tick(60.0, Default::default(), T0);
    }
    let r = run_cost(&p);
    assert!(r.problems.is_empty(), "{:?}", r.problems);
    assert!(near(r.hours, 1.0));
    assert!(
        near(r.of(Concept::Energy), 3.0),
        "1 kWh a 3: {}",
        r.of(Concept::Energy)
    );
    assert!(near(r.of(Concept::Labor), 300.0), "2 × 100 × 1,5");
    assert!(
        near(r.of(Concept::Overhead), 1.0),
        "730 al mes es 1 por hora"
    );
    let lines = |subject: &str| -> Vec<Concept> {
        r.lines
            .iter()
            .filter(|l| l.subject == subject)
            .map(|l| l.concept)
            .collect()
    };
    assert_eq!(lines("TK-101"), vec![Concept::ResourceBusy]);
    assert_eq!(
        lines("TK-102"),
        vec![Concept::ResourceIdle],
        "apagado: solo su ocio"
    );
    assert!(near(r.of(Concept::ResourceIdle), 10.0));
    let sum: f64 = r.by_concept().iter().map(|(_, v)| v).sum();
    assert!(near(sum, r.total()));
    assert!(near(r.total(), 3.0 + 300.0 + 1.0 + 50.0 + 10.0));
    assert!(near(r.idle_pct(), 100.0 * 10.0 / r.total()));
}

fn brewed(policy: PickPolicy) -> (Plant, ElementId) {
    let mut p = plant(CostSettings {
        materials: vec![StandardCost {
            material_id: ElementId::new("lupulo"),
            per_unit: 500.0.into(),
        }],
        scrap_pct: 10.0.into(),
        ..CostSettings::default()
    });
    p.project.settings.store.policy = policy;
    let b = stock(&mut p, "malta", 3.0, Some(date(2027, 6, 1)), "MAL-B");
    let a = stock(&mut p, "malta", 4.0, Some(date(2027, 1, 1)), "MAL-A");
    stock(&mut p, "lupulo", 0.1, None, "LUP-1");
    stock(&mut p, "levadura", 2.0, Some(date(2027, 3, 1)), "LEV-1");
    for lot in &mut p.project.inventory.lots {
        lot.unit_cost = if lot.id == a {
            Some(20.0)
        } else if lot.id == b {
            Some(30.0)
        } else {
            lot.unit_cost
        };
    }
    let batch = p
        .execute(
            Command::Batch(BatchCommand::Create {
                recipe_id: ElementId::new("pale-ale"),
            }),
            user("supervisor"),
            T0,
        )
        .map(|e| e.source_id.clone())
        .unwrap_or_else(|e| panic!("{e}"));
    for stage in [
        Stage::E1WaterHeating,
        Stage::E2Mashing,
        Stage::E3Lautering,
        Stage::E4Boil,
    ] {
        let forced = p.execute(Command::ForceStage { stage }, user("supervisor"), T0);
        assert!(forced.is_ok(), "{forced:?}");
    }
    (p, batch)
}

#[test]
fn materials_are_valued_by_the_lot_that_left() {
    // FEFO: 4 kg de MAL-A a 20 y 1 kg de MAL-B a 30; lúpulo 0,06 kg al estándar de 500.
    let (p, batch) = brewed(PickPolicy::Fefo);
    let r = batch_cost(&p, &batch).unwrap_or_else(|| panic!("sin costo"));
    assert!(
        near(r.of(Concept::Materials), 80.0 + 30.0 + 30.0),
        "{}",
        r.of(Concept::Materials)
    );
    assert!(near(r.of(Concept::Scrap), 14.0), "10 % de merma");
    assert!(near(r.liters, 20.0), "sin medida, los esperados");
    assert_eq!(
        r.per_liter().map(|v| (v * 1000.0).round()),
        Some((r.total() / 20.0 * 1000.0).round())
    );
    assert!(r.problems.iter().any(|p| p.contains("Levadura")) || r.problems.is_empty());
    // FIFO: entró primero MAL-B, así que 3 kg a 30 y 2 kg a 20.
    let (p, batch) = brewed(PickPolicy::Fifo);
    let r = batch_cost(&p, &batch).unwrap_or_else(|| panic!("sin costo"));
    assert!(
        near(r.of(Concept::Materials), 90.0 + 40.0 + 30.0),
        "{}",
        r.of(Concept::Materials)
    );
}

#[test]
fn formulas_read_costs_and_rates_without_looping() {
    let (mut p, _) = brewed(PickPolicy::Fefo);
    p.project.costs.energy.per_kwh = 3.0.into();
    p.project.costs.services.push(Service {
        name: "Agua".into(),
        unit: "L".into(),
        price: Rate::Formula("=TARIFA(\"agua\")".into()),
        per_batch: 100.0.into(),
        per_hour: 0.0.into(),
    });
    p.project.costs.overheads.push(Overhead {
        name: "Mal".into(),
        amount: Rate::Formula("=COSTO()".into()),
        every: Every::Hour,
    });
    let num = |src: &str| p.evaluate(src).as_num().ok();
    assert_eq!(num("TARIFA(\"energia\")"), Some(3.0));
    assert_eq!(num("COSTO(\"materiales\"; \"lote\")"), Some(140.0));
    assert!(
        p.evaluate("TARIFA(\"agua\")").error().is_some(),
        "se usa a sí misma"
    );
    let r = run_cost(&p);
    assert!(
        r.problems.iter().any(|x| x.contains("COSTO")),
        "{:?}",
        r.problems
    );
    assert!(
        r.problems.iter().any(|x| x.starts_with("Agua")),
        "{:?}",
        r.problems
    );
    assert!(p.evaluate("COSTO(\"nada\")").error().is_some());
}

#[test]
fn bad_settings_are_refused_and_good_ones_undo() {
    let mut p = plant(CostSettings::default());
    let mut costs = CostSettings::default();
    costs.energy.per_kwh = Rate::Formula("=1+".into());
    let bad = Command::Edit(crate::command::EditCommand::SetCosts {
        costs: Box::new(costs.clone()),
    });
    assert!(p.execute(bad, user("admin"), T0).is_err());
    costs.energy.per_kwh = 2.5.into();
    let good = Command::Edit(crate::command::EditCommand::SetCosts {
        costs: Box::new(costs),
    });
    assert!(
        p.execute(good.clone(), user("operador"), T0).is_err(),
        "el operador no edita costos"
    );
    assert!(p.execute(good, user("admin"), T0).is_ok());
    assert_eq!(p.project.costs.energy.per_kwh, Rate::Value(2.5));
    assert!(p.execute(Command::Undo, user("admin"), T0).is_ok());
    assert_eq!(p.project.costs, CostSettings::default());
}
