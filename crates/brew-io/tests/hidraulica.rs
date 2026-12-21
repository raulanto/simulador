//! Hidráulica y problemas de línea en la plantilla HERMS: el caudal de P-101 sale de su curva
//! contra la de la ruta, y una obstrucción, una fuga o una ruptura cambian lo que llega y dejan
//! sus eventos.

use brew_core::piping::{PipeCommand, PipeFault, ScheduledFault};
use brew_core::{Command, ElementId, EventKind, Plant, UserId};
use brew_io::SimDriver;
use jiff::Timestamp;

const TEMPLATE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../projects/plantilla-herms.brew.json"
);

fn id(s: &str) -> ElementId {
    ElementId::new(s)
}

fn run(plant: &mut Plant, c: Command) {
    plant
        .execute(c, UserId("supervisor".into()), Timestamp::UNIX_EPOCH)
        .map(|_| ())
        .unwrap_or_else(|e| panic!("{e}"));
}

fn step(plant: &mut Plant, driver: &mut SimDriver) {
    driver.mirror(&plant.project);
    let readings = driver.step();
    plant.tick(1.0, readings, Timestamp::UNIX_EPOCH);
    plant.observe_piping(driver.simulation().observations());
}

/// TK-101 con agua y P-101 en marcha unos segundos, con un problema en l-003 (salida de la
/// bomba). Devuelve el caudal de la bomba, lo que llegó a TK-102 y la planta.
fn pump_with(fault: Option<PipeFault>) -> (f64, f64, Plant) {
    let project = brew_store::load(TEMPLATE).unwrap_or_else(|e| panic!("{e}"));
    let mut driver = SimDriver::new(&project, 7, 1.0);
    let mut plant = Plant::new(project, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"));
    run(
        &mut plant,
        Command::TurnOn {
            equipment_id: id("xv-100"),
        },
    );
    for _ in 0..120 {
        step(&mut plant, &mut driver);
    }
    run(
        &mut plant,
        Command::TurnOff {
            equipment_id: id("xv-100"),
        },
    );
    if let Some(fault) = fault {
        let fault = ScheduledFault {
            fault,
            start_s: 0.0,
            duration_s: None,
        };
        run(
            &mut plant,
            Command::Pipe(PipeCommand::SetFault {
                connection_id: id("l-003"),
                fault,
            }),
        );
    }
    run(
        &mut plant,
        Command::TurnOn {
            equipment_id: id("p-101"),
        },
    );
    for _ in 0..20 {
        step(&mut plant, &mut driver);
    }
    let sim = driver.simulation();
    let arrived = sim.vessel(&id("tk-102")).map_or(0.0, |v| v.volume_l);
    (sim.flow(&id("p-101")), arrived, plant)
}

fn has(plant: &Plant, f: impl Fn(&EventKind) -> bool) -> bool {
    plant.log().all().iter().any(|e| f(&e.kind))
}

#[test]
fn blockage_lowers_the_flow_and_a_full_one_stops_it() {
    let (free, _, _) = pump_with(None);
    let (half, _, _) = pump_with(Some(PipeFault::Blockage { pct: 80.0 }));
    let (shut, arrived, _) = pump_with(Some(PipeFault::Blockage { pct: 100.0 }));
    assert!(half < free * 0.95, "libre {free}, obstruida {half}");
    assert_eq!(shut, 0.0);
    assert_eq!(arrived, 0.0);
}

#[test]
fn a_stuck_valve_throttles_or_shuts_the_line() {
    let (free, _, _) = pump_with(None);
    let (half, _, _) = pump_with(Some(PipeFault::StuckValve { open_pct: 20.0 }));
    let (shut, _, _) = pump_with(Some(PipeFault::StuckValve { open_pct: 0.0 }));
    assert!(half < free * 0.95, "libre {free}, trabada {half}");
    assert_eq!(shut, 0.0);
}

#[test]
fn leak_loses_product_and_rupture_loses_all_with_events() {
    let (q, free, _) = pump_with(None);
    assert!(q > 0.0 && free > 0.0);
    let (_, leaked, plant) = pump_with(Some(PipeFault::Leak { pct: 50.0 }));
    assert!(
        leaked < free * 0.7,
        "sin fuga {free} L, con fuga {leaked} L"
    );
    assert!(plant.pipe_loss_l(&id("l-003")) > 1.0);
    assert!(has(&plant, |k| matches!(
        k,
        EventKind::Piping(brew_core::event::PipingEvent::Loss { .. })
    )));
    let (_, none, plant) = pump_with(Some(PipeFault::Rupture));
    assert_eq!(none, 0.0);
    assert!(has(&plant, |k| matches!(
        k,
        EventKind::Piping(brew_core::event::PipingEvent::Rupture)
    )));
}

/// La temperatura ambiente de la configuración es la de los recipientes vacíos y hacia la que
/// se enfrían.
#[test]
fn ambient_temperature_comes_from_the_project_settings() {
    let mut project = brew_store::load(TEMPLATE).unwrap_or_else(|e| panic!("{e}"));
    project.settings.simulation.ambient_c = 30.0;
    let driver = SimDriver::new(&project, 7, 1.0);
    let sim = driver.simulation();
    assert_eq!(sim.ambient_c(), 30.0);
    let tank = sim.vessel(&id("tk-101")).map(|v| v.temp_c);
    assert_eq!(tank, Some(30.0));
}

#[test]
fn a_line_below_its_freezing_point_freezes_without_a_programmed_fault() {
    use brew_core::piping::Observation;
    let mut project = brew_store::load(TEMPLATE).unwrap_or_else(|e| panic!("{e}"));
    project.settings.simulation.ambient_c = -5.0;
    let mut driver = SimDriver::new(&project, 7, 1.0);
    driver.mirror(&project);
    driver.step();
    let frozen = driver
        .simulation()
        .observations()
        .iter()
        .any(|o| matches!(o.what, Observation::Frozen { .. }));
    assert!(frozen, "con -5 °C alguna línea de agua se congela");
}
