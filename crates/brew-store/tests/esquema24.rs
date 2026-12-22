//! Esquema 24: un archivo de la versión 23 abre sin línea de envasado; la plantilla HERMS trae
//! una línea válida que envasa el lote de BT-301 en botellas, cajas y producto terminado.

use brew_core::packaging::{LineState, PackagingCommand};
use brew_core::production::BatchCommand;
use brew_core::{Command, ElementId, Plant, Stage, UserId};

fn dir() -> &'static std::path::Path {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn version_23_opens_without_a_packaging_line() {
    let json = std::fs::read_to_string(dir().join("tests/fixtures/plantilla-v23.brew.json"))
        .unwrap_or_default();
    assert!(json.contains("\"schema\": 23"));
    let Ok(p) = brew_store::from_str(&json) else {
        panic!("no abre")
    };
    assert!(p.packaging.is_empty());
    assert!(p.inventory.lots.iter().all(|l| l.batch_id.is_none()));
}

#[test]
fn herms_line_packages_the_batch_into_finished_goods() {
    let Ok(project) = brew_store::load(dir().join("../../projects/plantilla-herms.brew.json"))
    else {
        panic!("no abre")
    };
    assert_eq!(
        brew_core::packaging::problems(&project, &project.packaging),
        Vec::<String>::new()
    );
    assert_eq!(project.packaging.stations.len(), 8);
    let t0 = jiff::Timestamp::UNIX_EPOCH;
    let Ok(mut plant) = Plant::new(project, t0) else {
        panic!("planta")
    };
    let sup = UserId("supervisor".into());
    let run = |c: Command, plant: &mut Plant| {
        let r = plant
            .execute(c, sup.clone(), t0)
            .map(|e| e.source_id.clone());
        assert!(r.is_ok(), "{r:?}");
    };
    run(
        Command::Batch(BatchCommand::Create {
            recipe_id: ElementId::new("pale-ale-20"),
        }),
        &mut plant,
    );
    run(
        Command::ForceStage {
            stage: Stage::E8ReadyForPackaging,
        },
        &mut plant,
    );
    run(
        Command::Packaging(PackagingCommand::Start { liters: None }),
        &mut plant,
    );
    // 20 L en botellas de 355 mL; 15 min de cambio de formato en la enjuagadora.
    assert_eq!(plant.packaging().planned, 56);
    for _ in 0..3600 {
        plant.tick(1.0, Default::default(), t0);
    }
    let r = plant.packaging();
    assert_eq!(r.state, LineState::Done);
    assert!(r.bottles > 48 && r.bottles <= 56, "{}", r.bottles);
    assert_eq!(r.cases, 2);
    let batch = plant.project.batches[0].id.clone();
    let made = plant.project.inventory.produced_from(&batch);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].material_id, ElementId::new("pale-355"));
    let cost = brew_core::cost::batch_cost(&plant, &batch);
    assert!(cost.is_some_and(|c| c.per_bottle().is_some_and(|b| b > 4.5)));
}
