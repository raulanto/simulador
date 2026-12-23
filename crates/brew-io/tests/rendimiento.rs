//! Medida de rendimiento sin ventana: HERMS con un lote y la cocción, 1 h, 8 h y 1 día
//! simulados. Se corre a mano en release:
//! `cargo test -p brew-io --release --test rendimiento -- --ignored --nocapture`.

use std::time::Instant;

use brew_core::{BatchCommand, Command, ElementId, Plant, UserId};
use brew_io::SimDriver;
use jiff::Timestamp;

const TEMPLATE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../projects/plantilla-herms.brew.json"
);
const T0: Timestamp = Timestamp::UNIX_EPOCH;

#[test]
#[ignore = "medida a mano, en release"]
fn un_dia_de_herms() {
    let t = Instant::now();
    let project = match brew_store::load(TEMPLATE) {
        Ok(p) => p,
        Err(e) => panic!("la plantilla no carga: {e}"),
    };
    println!("cargar HERMS: {:?}", t.elapsed());
    let mut driver = SimDriver::new(&project, 7, 1.0);
    let Ok(mut plant) = Plant::new(project, T0) else {
        panic!("la plantilla no es válida")
    };
    let user = UserId("supervisor".into());
    for c in [
        Command::Batch(BatchCommand::Create {
            recipe_id: ElementId::new("pale-ale-20"),
        }),
        Command::StartSequence {
            sequence_id: ElementId::new("sq-coccion"),
        },
    ] {
        if let Err(e) = plant.execute(c, user.clone(), T0) {
            panic!("comando rechazado: {e}");
        }
    }
    let start = Instant::now();
    let mut done = 0u64;
    for hours in [1u64, 4, 8, 12, 16, 20, 24] {
        let lap = Instant::now();
        let steps = hours * 3600 - done;
        let mut part = [0f64; 4];
        for _ in 0..steps {
            let a = Instant::now();
            driver.mirror(&plant.project);
            driver.absorb(plant.log().all());
            let b = Instant::now();
            let readings = driver.step();
            let c = Instant::now();
            plant.tick(1.0, readings, T0);
            let d = Instant::now();
            plant.observe_piping(driver.simulation().observations());
            let e = Instant::now();
            for (k, x) in [b - a, c - b, d - c, e - d].iter().enumerate() {
                part[k] += x.as_secs_f64();
            }
        }
        println!(
            "  copiar {:.2} s, motor {:.2} s, planta {:.2} s, tuberías {:.2} s",
            part[0], part[1], part[2], part[3]
        );
        done += steps;
        let el = lap.elapsed().as_secs_f64();
        let json = brew_store::to_string(&plant.project).map_or(0, |s| s.len());
        println!(
            "{hours:>2} h: tramo {el:.2} s ({:.0} pasos/s), total {:.2} s, eventos {}, \
             movimientos {}, proyecto {} KiB",
            steps as f64 / el,
            start.elapsed().as_secs_f64(),
            plant.log().all().len(),
            plant.project.inventory.movements().len(),
            json / 1024
        );
    }
    let t = Instant::now();
    let rows = brew_core::stats::report(&plant, None).rows.len();
    println!("reporte de estadísticas: {:?} ({rows} filas)", t.elapsed());
}

#[test]
#[ignore = "medida a mano, en release"]
fn experimento_de_20_replicas() {
    use brew_core::experiment::{Experiment, ResponseKind};
    use brew_io::experiment::{Update, run_experiment, workers};
    use std::sync::atomic::AtomicBool;
    let project = match brew_store::load(TEMPLATE) {
        Ok(p) => p,
        Err(e) => panic!("la plantilla no carga: {e}"),
    };
    let mut e = Experiment::new(ElementId::new("exp-medida"), "Medida");
    e.replications = 20;
    e.duration_s = 4.0 * 3600.0;
    e.warmup_s = 600.0;
    e.start_sequence = project.sequences.first().map(|s| s.id.clone());
    e.responses = vec![ResponseKind::EnergyKwh, ResponseKind::StageReached];
    let (tx, rx) = std::sync::mpsc::channel();
    let t = Instant::now();
    run_experiment(&project, &e, workers(20), &AtomicBool::new(false), &tx);
    drop(tx);
    let done = rx
        .iter()
        .filter(|u| matches!(u, Update::Replica { .. }))
        .count();
    println!(
        "20 réplicas de 4 h en {} hilos: {:.2} s ({done} terminadas)",
        workers(20),
        t.elapsed().as_secs_f64()
    );
}
