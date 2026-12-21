//! Etapas configurables: la lista se edita de una vez, con deshacer, y la planta la sigue.

use jiff::Timestamp;

use super::Plant;
use crate::stage::{Stage, StageDef, StageRule, brewing_stages};
use crate::test_support::{project, store_project};
use crate::{Command, CommandError, EditCommand, UserId};

fn run(p: &mut Plant, c: Command) -> Result<(), CommandError> {
    p.execute(c, UserId("ana".into()), Timestamp::UNIX_EPOCH)
        .map(|_| ())
}

fn set(p: &mut Plant, defs: Vec<StageDef>, rules: Vec<StageRule>) -> Result<(), CommandError> {
    run(p, Command::Edit(EditCommand::SetStages { defs, rules }))
}

fn plant() -> Plant {
    let mut p = project();
    p.recipes.clear();
    Plant::new(p, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn own_stages_replace_the_brewing_ones_and_undo_restores_them() {
    let mut p = plant();
    let mut defs = vec![
        StageDef::new(0, "A0", "Captación"),
        StageDef::new(20, "A1", "Cloración"),
        StageDef::new(30, "A2", "Distribución"),
    ];
    defs[2].can_force = false;
    assert_eq!(set(&mut p, defs, vec![]), Ok(()));
    assert_eq!(p.project.stage_text(p.stage), "A0 · Captación");
    assert_eq!(p.project.next_stage(p.stage), Some(Stage(20)));
    assert_eq!(
        run(&mut p, Command::ForceStage { stage: Stage(20) }),
        Ok(())
    );
    assert!(p.log().all().iter().any(|e| {
        e.kind
            .describe(&e.source_id)
            .contains("A0 · Captación → A1 · Cloración")
    }));
    assert!(
        run(&mut p, Command::ForceStage { stage: Stage(30) }).is_err(),
        "A2 no se puede forzar"
    );
    assert!(run(&mut p, Command::ForceStage { stage: Stage(9) }).is_err());
    run(&mut p, Command::Undo).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(p.project.stage_defs, brewing_stages());
    assert_eq!(
        p.stage,
        Stage(0),
        "la etapa A1 ya no está: vuelve a la primera"
    );
}

#[test]
fn bad_lists_are_rejected() {
    let mut p = plant();
    assert!(set(&mut p, vec![], vec![]).is_err(), "vacía");
    let dup = vec![StageDef::new(0, "E0", "a"), StageDef::new(1, "e0", "b")];
    assert!(set(&mut p, dup, vec![]).is_err(), "código repetido");
    let without_current = vec![StageDef::new(1, "E1", "b")];
    assert!(
        set(&mut p, without_current, vec![]).is_err(),
        "quita la actual"
    );
    let orphan = StageRule {
        stage: Stage(7),
        entry: vec![],
        exit: vec![],
    };
    let one = vec![StageDef::new(0, "E0", "a")];
    assert!(set(&mut p, one, vec![orphan]).is_err(), "regla sin etapa");
    let mut sp = store_project();
    sp.users.clear();
    let mut used = Plant::new(sp, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"));
    let short: Vec<StageDef> = brewing_stages().into_iter().take(3).collect();
    let err = set(&mut used, short, vec![]);
    assert!(
        matches!(&err, Err(CommandError::InvalidParameter(m)) if m.contains("receta")),
        "{err:?}"
    );
}
