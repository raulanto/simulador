//! Módulos estilo Arena: llegadas que reciben material real, decisiones por probabilidad con
//! semilla, cola en un recurso y Batch que reserva la receta.

use super::run_tests::{T0, id};
use super::*;
use crate::materials::LotStatus;
use crate::sequence::{Disposal, Distribution, Next, Sequence, Step, StepKind};
use crate::test_support::{stock, store_project, user};

fn chain(mut steps: Vec<Step>) -> Sequence {
    let n = steps.len();
    for (i, s) in steps.iter_mut().enumerate() {
        if s.next == Next::Following {
            s.next = if i + 1 < n {
                Next::To(id(&format!("n{}", i + 2)))
            } else {
                Next::End
            };
        }
    }
    Sequence {
        id: id("sq-a"),
        name: "Arena".into(),
        steps,
        start: None,
    }
}

fn node(i: usize, kind: StepKind) -> Step {
    Step::new(format!("n{i}"), kind, kind.label())
}

fn plant(seq: Sequence) -> Plant {
    let mut p = store_project();
    p.sequences = vec![seq];
    match Plant::new(p, T0) {
        Ok(plant) => plant,
        Err(e) => panic!("{e}"),
    }
}

fn go(p: &mut Plant, ticks: usize) {
    let started = p.execute(
        Command::StartSequence {
            sequence_id: id("sq-a"),
        },
        user("supervisor"),
        T0,
    );
    assert!(started.is_ok(), "{started:?}");
    for _ in 0..ticks {
        p.tick(1.0, Default::default(), T0);
    }
}

/// Create 3 lotes de malta cada 10 s → Process de 5 s, capacidad 1 → Decide 50 % → Dispose.
fn reception(chance: f64) -> Sequence {
    let mut create = node(1, StepKind::Create);
    create.params.material_id = Some(id("malta"));
    create.params.supplier_id = Some(id("prov-1"));
    create.params.quantity = 25.0;
    create.params.count = 3;
    create.params.interval_s = 2.0;
    let mut inspect = node(2, StepKind::Module);
    inspect.params.capacity = 1;
    inspect.params.duration = Some(Distribution::Fixed(5.0));
    let mut decide = node(3, StepKind::Decide);
    decide.params.chance = Some(chance);
    decide.fail_to = Some(id("n5"));
    let mut keep = node(4, StepKind::Storage);
    keep.params.inspection = Some(crate::materials::Inspection::Approved);
    keep.next = Next::End;
    let mut reject = node(5, StepKind::Dispose);
    reject.params.disposal = Disposal::Rejected;
    chain(vec![create, inspect, decide, keep, reject])
}

#[test]
fn create_receives_real_lots_and_the_resource_queues_them() {
    let mut p = plant(reception(1.0));
    go(&mut p, 5);
    // Tres llegadas: la primera al arrancar y dos cada 2 s; el recurso atiende de una en una
    // (una usándolo y dos en cola).
    assert_eq!(p.project.inventory.lots.len(), 3);
    let run = p.run().map(|r| r.at(1));
    assert_eq!(run, Some((1, 2)));
    go_on(&mut p, 30);
    let lots = &p.project.inventory.lots;
    assert!(
        lots.iter().all(|l| l.status == LotStatus::Approved),
        "{lots:?}"
    );
    assert_eq!(
        p.run().map(|r| r.status),
        Some(crate::sequence::RunStatus::Finished)
    );
    let busy = p.run().map_or(0.0, |r| r.stats[1].busy_s);
    assert!((busy - 15.0).abs() < 1.5, "{busy}");
}

fn go_on(p: &mut Plant, ticks: usize) {
    for _ in 0..ticks {
        p.tick(1.0, Default::default(), T0);
    }
}

fn statuses(seed_runs: usize) -> Vec<Vec<LotStatus>> {
    (0..seed_runs)
        .map(|_| {
            let mut p = plant(reception(0.5));
            go(&mut p, 40);
            p.project.inventory.lots.iter().map(|l| l.status).collect()
        })
        .collect()
}

#[test]
fn decide_by_chance_is_the_same_every_run() {
    let runs = statuses(2);
    assert_eq!(runs[0], runs[1]);
    assert_eq!(runs[0].len(), 3);
    assert!(
        runs[0]
            .iter()
            .all(|s| matches!(s, LotStatus::Approved | LotStatus::Rejected))
    );
}

#[test]
fn batch_groups_entities_and_reserves_the_recipe() {
    let mut create = node(1, StepKind::Create);
    create.params.count = 2;
    let mut batch = node(2, StepKind::Batch);
    batch.params.count = 2;
    batch.params.recipe_id = Some(id("pale-ale"));
    let mut seq = chain(vec![create, batch, node(3, StepKind::Record)]);
    seq.steps[0].params.interval_s = 1.0;
    let mut p = plant(seq);
    for (m, q, l) in [
        ("malta", 10.0, "M1"),
        ("lupulo", 1.0, "L1"),
        ("levadura", 2.0, "Y1"),
    ] {
        stock(&mut p, m, q, None, l);
    }
    go(&mut p, 5);
    assert_eq!(p.project.batches.len(), 1);
    let malt = p
        .project
        .inventory
        .lots
        .iter()
        .find(|l| l.material_id == id("malta"))
        .map(|l| l.id.clone());
    let reserved = malt.map_or(0.0, |l| p.project.inventory.reserved(&l, None));
    assert!((reserved - 5.0).abs() < 1e-9, "{reserved}");
    let record = p
        .run()
        .map_or(0.0, |r| r.stats.get(2).map_or(0.0, |s| s.record));
    assert_eq!(record, 1.0, "dos entidades se juntaron en una");
}

#[test]
fn starting_a_reception_asks_the_permission_of_its_nodes() {
    // El operador puede recibir, pero no dictaminar el lote (nodo Almacenamiento).
    let mut p = plant(reception(1.0));
    let r = p.execute(
        Command::StartSequence {
            sequence_id: id("sq-a"),
        },
        user("operador"),
        T0,
    );
    assert!(
        matches!(r, Err(CommandError::Denied { permission, .. }) if permission == crate::auth::Permission::InspectMaterial.label()),
        "{r:?}"
    );
}

#[test]
fn predefined_process_runs_the_called_sequence_and_comes_back() {
    let mut call = node(1, StepKind::Predefined);
    call.params.call = Some(id("sq-b"));
    let seq = chain(vec![call, node(2, StepKind::Record)]);
    let mut wait = Step::new("w", StepKind::Delay, "Esperar");
    wait.params.duration = Some(Distribution::Fixed(3.0));
    let sub = Sequence {
        id: id("sq-b"),
        name: "Sub".into(),
        steps: vec![wait],
        start: None,
    };
    let mut p = store_project();
    p.sequences = vec![seq, sub];
    let mut p = Plant::new(p, T0).unwrap_or_else(|e| panic!("{e}"));
    go(&mut p, 3);
    assert_eq!(p.run().map(|r| r.sequence_id.0.as_str()), Some("sq-b"));
    go_on(&mut p, 5);
    let run = p.run();
    assert_eq!(
        run.map(|r| r.status),
        Some(crate::sequence::RunStatus::Finished)
    );
    assert_eq!(run.map(|r| r.sequence_id.0.as_str()), Some("sq-a"));
}
