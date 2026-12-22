//! Ejecutor de experimentos (ADR 0007): cada réplica clona el proyecto, le pone su semilla y
//! los cambios del escenario, y corre planta y motor sin ventana hasta la duración. Las
//! réplicas se reparten entre hilos de trabajo; cada resultado sale por un canal en cuanto
//! termina, y una bandera compartida cancela las que faltan.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;

use brew_core::experiment::{Collector, Experiment, Override};
use brew_core::{Command, Mode, Plant, Project, event::UserId};
use jiff::{SignedDuration, Timestamp};

use crate::SimDriver;

/// Inicio fijo de las marcas de las réplicas: así la bitácora de una réplica se repite igual.
const EPOCH_S: i64 = 1_767_225_600;

/// Lo que avisa el ejecutor.
#[derive(Debug, Clone, PartialEq)]
pub enum Update {
    /// Terminó la réplica `k` (desde 0) con un valor por variable.
    Replica { k: u32, values: Vec<Option<f64>> },
    /// La réplica no pudo correr.
    Failed { k: u32, reason: String },
    /// No queda ninguna; `cancelled` si se pidió parar.
    Finished { cancelled: bool },
}

/// Hilos que conviene usar: los núcleos menos uno (la ventana), al menos uno.
pub fn workers(replications: u32) -> usize {
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    cores
        .saturating_sub(1)
        .clamp(1, replications.max(1) as usize)
}

/// El proyecto de la réplica `k`: su semilla, modo prueba, sin usuarios (las réplicas solo
/// simulan) y con los cambios del escenario.
pub fn scenario(project: &Project, exp: &Experiment, k: u32) -> Project {
    let mut p = project.clone();
    p.settings.simulation.seed = exp.seed(k);
    p.mode = Mode::Test;
    p.users.clear();
    p.experiments = Default::default();
    for o in &exp.overrides {
        match o {
            Override::Power {
                equipment_id,
                watts,
            } => {
                if let Some(e) = p.equipment_mut(equipment_id) {
                    e.power_w = Some(*watts);
                }
            }
            Override::Ambient { celsius } => p.settings.simulation.ambient_c = *celsius,
        }
    }
    p
}

/// Corre una réplica. `None` si se canceló a medio camino.
pub fn run_replica(
    project: &Project,
    exp: &Experiment,
    k: u32,
    cancel: &AtomicBool,
) -> Result<Option<Vec<Option<f64>>>, String> {
    let p = scenario(project, exp, k);
    let (seed, dt) = (
        p.settings.simulation.seed,
        p.settings.simulation.dt_s.max(0.001),
    );
    let epoch = Timestamp::from_second(EPOCH_S).unwrap_or(Timestamp::UNIX_EPOCH);
    let mut driver = SimDriver::new(&p, seed, dt);
    driver.set_epoch(epoch);
    let mut plant = Plant::new(p, epoch).map_err(|e| e.to_string())?;
    let user = UserId("experimento".into());
    if let Some(sequence_id) = exp.start_sequence.clone() {
        plant
            .execute(Command::StartSequence { sequence_id }, user, epoch)
            .map_err(|e| e.to_string())?;
    }
    let mut collect = Collector::new(exp);
    let steps = (exp.duration_s / dt).ceil() as u64;
    let mut warmed = false;
    for i in 1..=steps {
        if i % 256 == 0 && cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }
        driver.mirror(&plant.project);
        driver.absorb(plant.log().all());
        let readings = driver.step();
        let t = i as f64 * dt;
        let wall = epoch
            .checked_add(SignedDuration::from_secs_f64(t))
            .unwrap_or(epoch);
        plant.tick(dt, readings, wall);
        plant.observe_piping(driver.simulation().observations());
        // Al terminar el calentamiento se borra lo medido (ADR 0008).
        if !warmed && t > exp.warmup_s {
            plant.reset_stats();
            warmed = true;
        }
        collect.observe(&plant, t, dt);
    }
    Ok(Some(collect.finish(&plant)))
}

/// Corre todas las réplicas en `workers` hilos y avisa por `tx`. Bloquea hasta terminar: quien
/// no quiera esperar lo llama desde un hilo propio.
pub fn run_experiment(
    project: &Project,
    exp: &Experiment,
    workers: usize,
    cancel: &AtomicBool,
    tx: &Sender<Update>,
) {
    let next = AtomicU32::new(0);
    std::thread::scope(|s| {
        for _ in 0..workers.max(1) {
            s.spawn(|| {
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    if k >= exp.replications || cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    let update = match run_replica(project, exp, k, cancel) {
                        Ok(Some(values)) => Update::Replica { k, values },
                        Ok(None) => break,
                        Err(reason) => Update::Failed { k, reason },
                    };
                    // Si nadie escucha ya, se deja de correr.
                    if tx.send(update).is_err() {
                        cancel.store(true, Ordering::Relaxed);
                        break;
                    }
                }
            });
        }
    });
    let _ = tx.send(Update::Finished {
        cancelled: cancel.load(Ordering::Relaxed),
    });
}
