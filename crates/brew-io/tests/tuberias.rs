//! Sensores en tuberías de la plantilla HERMS: leen el fluido que pasa.

use brew_core::{Command, ElementId, Plant, UserId};
use brew_io::SimDriver;
use jiff::Timestamp;

const TEMPLATE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../projects/plantilla-herms.brew.json"
);

#[test]
fn ft_101_reads_the_pump_flow_only_while_it_runs() {
    let project = brew_store::load(TEMPLATE).unwrap_or_else(|e| panic!("{e}"));
    let mut driver = SimDriver::new(&project, 7, 1.0);
    let mut plant = Plant::new(project, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"));
    let ft = ElementId::new("ft-101");
    assert!(plant.project.sensor(&ft).is_some_and(|s| s.pipe.is_some()));
    let step = |plant: &mut Plant, driver: &mut SimDriver| {
        driver.mirror(&plant.project);
        let readings = driver.step();
        plant.tick(1.0, readings, Timestamp::UNIX_EPOCH);
    };
    let run = |plant: &mut Plant, c| {
        plant
            .execute(c, UserId("supervisor".into()), Timestamp::UNIX_EPOCH)
            .map(|_| ())
            .unwrap_or_else(|e| panic!("{e}"))
    };
    // Agua en TK-101 abriendo la toma un rato.
    run(
        &mut plant,
        Command::TurnOn {
            equipment_id: ElementId::new("xv-100"),
        },
    );
    for _ in 0..120 {
        step(&mut plant, &mut driver);
    }
    run(
        &mut plant,
        Command::TurnOff {
            equipment_id: ElementId::new("xv-100"),
        },
    );
    step(&mut plant, &mut driver);
    assert_eq!(
        plant.readings().get(&ft).copied(),
        Some(0.0),
        "P-101 parada"
    );
    run(
        &mut plant,
        Command::TurnOn {
            equipment_id: ElementId::new("p-101"),
        },
    );
    for _ in 0..10 {
        step(&mut plant, &mut driver);
    }
    // El caudal sale del punto de operación de P-101 (0,3 L/s a 4 m) contra líneas DN 25
    // cortas: corre cerca del final de su curva.
    let q = plant.readings().get(&ft).copied().unwrap_or_default();
    let real = driver.simulation().flow(&ElementId::new("p-101"));
    assert!(real > 0.3 && real < 0.7, "caudal de P-101: {real}");
    assert!((q - real).abs() < 0.05, "FT-101 lee {q} y pasan {real}");
}
