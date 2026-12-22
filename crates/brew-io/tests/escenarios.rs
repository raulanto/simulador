//! Escenarios de semilla fija sobre la plantilla HERMS: planta y motor juntos, paso a paso.

use brew_core::{
    BatchCommand, Command, ElementId, EquipmentState, EventKind, Plant, RunStatus, Severity, Stage,
    UserId,
};
use brew_io::SimDriver;
use jiff::Timestamp;

const TEMPLATE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../projects/plantilla-herms.brew.json"
);
const T0: Timestamp = Timestamp::UNIX_EPOCH;
/// Tope de una cocción: 4 h de simulación.
const MAX_STEPS: usize = 4 * 3600;

fn start(seed: u64) -> (Plant, SimDriver) {
    let project = match brew_store::load(TEMPLATE) {
        Ok(p) => p,
        Err(e) => panic!("la plantilla no carga: {e}"),
    };
    let driver = SimDriver::new(&project, seed, 1.0);
    let plant = match Plant::new(project, T0) {
        Ok(p) => p,
        Err(e) => panic!("la plantilla no es válida: {e}"),
    };
    (plant, driver)
}

fn step(plant: &mut Plant, driver: &mut SimDriver) {
    driver.mirror(&plant.project);
    driver.absorb(plant.log().all());
    let readings = driver.step();
    plant.tick(1.0, readings, T0);
}

fn execute(plant: &mut Plant, command: Command) {
    if let Err(e) = plant.execute(command, UserId("supervisor".into()), T0) {
        panic!("comando rechazado: {e}");
    }
}

fn brew(
    seed: u64,
    until: impl Fn(&Plant) -> bool,
    on_step: impl Fn(&mut Plant),
) -> (Plant, SimDriver) {
    let (mut plant, mut driver) = start(seed);
    step(&mut plant, &mut driver);
    execute(
        &mut plant,
        Command::Batch(BatchCommand::Create {
            recipe_id: ElementId::new("pale-ale-20"),
        }),
    );
    execute(
        &mut plant,
        Command::StartSequence {
            sequence_id: ElementId::new("sq-coccion"),
        },
    );
    for _ in 0..MAX_STEPS {
        step(&mut plant, &mut driver);
        on_step(&mut plant);
        if until(&plant) {
            break;
        }
    }
    (plant, driver)
}

fn run_over(plant: &Plant) -> bool {
    plant.run().is_some_and(|r| r.status.is_over())
}

fn messages(plant: &Plant) -> Vec<String> {
    plant.log().all().iter().map(|e| e.message()).collect()
}

#[test]
fn full_batch_without_faults() {
    let (plant, driver) = brew(42, run_over, |_| {});
    let log = messages(&plant);
    assert_eq!(
        plant.run().map(|r| r.status),
        Some(RunStatus::Finished),
        "{log:#?}"
    );
    assert_eq!(plant.stage, Stage::E6Fermentation, "{log:#?}");
    assert!(
        plant.log().at_least(Severity::Critical).next().is_none(),
        "sin eventos críticos: {log:#?}"
    );
    let fv = driver.simulation().vessel(&ElementId::new("fv-201"));
    let volume = fv.map_or(0.0, |v| v.volume_l);
    assert!(
        (25.0..40.0).contains(&volume),
        "mosto en el fermentador: {volume} L"
    );
    assert!(
        // 5 kg de malta en los 40 L del HLT, al 75 %: unos 29 puntos.
        fv.is_some_and(|v| v.density > 1020.0),
        "el macerado convirtió la malta del lote: {fv:?}"
    );
    assert!(
        fv.is_some_and(|v| v.temp_c < 22.0),
        "el intercambiador enfrió: {fv:?}"
    );
    let batch = plant.project.open_batch().map(|b| b.id.clone());
    let traced = batch
        .map(|b| plant.project.inventory.trace_back(&b))
        .unwrap_or_default();
    let lots: Vec<&str> = traced.iter().map(|t| t.supplier_lot.as_str()).collect();
    assert_eq!(lots, ["RED-2026-12", "MB-4471", "CAS-23-118", "US05-7731"]);
}

#[test]
fn pump_fault_in_lautering_stops_the_sequence() {
    let fault = |plant: &mut Plant| {
        let p102 = ElementId::new("p-102");
        let running = plant
            .project
            .equipment(&p102)
            .is_some_and(|e| e.state == EquipmentState::On);
        if plant.stage == Stage::E3Lautering && running {
            execute(plant, Command::InjectFault { equipment_id: p102 });
        }
    };
    let (plant, _) = brew(42, run_over, fault);
    let log = messages(&plant);
    assert_eq!(
        plant.run().map(|r| r.status),
        Some(RunStatus::Failed),
        "{log:#?}"
    );
    assert_eq!(plant.stage, Stage::E3Lautering);
    assert!(
        plant
            .log()
            .all()
            .iter()
            .any(|e| matches!(e.kind, EventKind::FaultInjected))
    );
    assert!(
        plant
            .log()
            .all()
            .iter()
            .any(|e| matches!(e.kind, EventKind::SequenceFailed { .. }))
    );
    assert_eq!(
        plant
            .project
            .equipment(&ElementId::new("eh-103"))
            .map(|e| e.state),
        Some(EquipmentState::Off),
        "nada calienta la olla sin mosto"
    );
}

#[test]
fn same_seed_same_events_and_other_seed_other_readings() {
    let ten_minutes = |p: &Plant| p.sim_time_s >= 600.0;
    let (a, da) = brew(7, ten_minutes, |_| {});
    let (b, db) = brew(7, ten_minutes, |_| {});
    let (_, dc) = brew(8, ten_minutes, |_| {});
    assert_eq!(messages(&a), messages(&b));
    assert_eq!(da.simulation().readings(), db.simulation().readings());
    assert_ne!(da.simulation().readings(), dc.simulation().readings());
}

#[test]
fn template_formulas_read_the_plant() {
    let (mut plant, mut driver) = start(7);
    for _ in 0..5 {
        step(&mut plant, &mut driver);
    }
    let f = &plant.project.formulas;
    for v in &f.variables {
        assert!(
            brew_core::formula::problems(f, v).is_empty(),
            "{} tiene problemas",
            v.name
        );
    }
    let Some(sheet) = f.sheet("Resumen") else {
        panic!("falta la hoja Resumen")
    };
    let env = plant.formula_env();
    let mut ev = brew_core::formula::Evaluator::new(&env);
    // B4 = HLT − macerado; con agua a temperatura ambiente es un número, no un error.
    let b4 = ev.cell(&sheet.name, 1, 3);
    assert!(b4.as_num().is_ok(), "B4 = {b4:?}");
    assert!(plant.evaluate("diferencia_herms").as_num().is_ok());
}
