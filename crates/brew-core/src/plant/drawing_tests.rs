//! Dibujo del P&ID: áreas con deshacer, bloqueo por área, renumeración con los instrumentos del
//! lazo, líneas de señal validadas y hoja.

use jiff::Timestamp;

use super::Plant;
use crate::drawing::{Area, SignalKind, SignalLine};
use crate::test_support::{project, user};
use crate::units::PositionMm;
use crate::{Command, CommandError, EditCommand, ElementId, EventKind};

fn at(x: f64, y: f64) -> PositionMm {
    PositionMm { x, y }
}

fn plant() -> Plant {
    let mut p = project();
    p.equipment[1].position = at(1000.0, 0.0);
    Plant::new(p, Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"))
}

fn run(p: &mut Plant, c: EditCommand) -> Result<(), CommandError> {
    p.execute(Command::Edit(c), user("admin"), Timestamp::UNIX_EPOCH)
        .map(|_| ())
}

fn area(code: &str, a: PositionMm, b: PositionMm) -> Box<Area> {
    Box::new(Area::rect(
        ElementId::new(format!("area-{code}")),
        code,
        "Prueba",
        a,
        b,
    ))
}

#[test]
fn areas_are_saved_undone_and_validated() {
    let mut p = plant();
    assert_eq!(
        run(
            &mut p,
            EditCommand::SetArea {
                area: area("200", at(-100.0, -100.0), at(2000.0, 1000.0))
            }
        ),
        Ok(())
    );
    assert_eq!(p.project.drawing.areas.len(), 1);
    assert!(matches!(
        p.log().all().last().map(|e| &e.kind),
        Some(EventKind::DrawingChanged { label }) if label.contains("200")
    ));
    let tk = p.project.equipment[0].clone();
    assert_eq!(p.project.area_of(&tk).map(|a| a.code.as_str()), Some("200"));
    let dup = area("200", at(0.0, 0.0), at(10.0, 10.0));
    let mut other = dup.clone();
    other.id = ElementId::new("otra");
    assert!(
        run(&mut p, EditCommand::SetArea { area: other }).is_err(),
        "código repetido"
    );
    let mut flat = area("300", at(0.0, 0.0), at(10.0, 10.0));
    flat.points.truncate(2);
    assert!(run(&mut p, EditCommand::SetArea { area: flat }).is_err());
    assert_eq!(
        p.execute(Command::Undo, user("admin"), Timestamp::UNIX_EPOCH)
            .map(|_| ()),
        Ok(())
    );
    assert!(p.project.drawing.areas.is_empty());
}

#[test]
fn locked_area_keeps_its_equipment_still() {
    let mut p = plant();
    let mut a = area("100", at(-100.0, -100.0), at(600.0, 600.0));
    a.locked = true;
    assert_eq!(run(&mut p, EditCommand::SetArea { area: a }), Ok(()));
    let moved = run(
        &mut p,
        EditCommand::MoveEquipment {
            equipment_id: ElementId::new("tk-101"),
            to: at(50.0, 50.0),
        },
    );
    assert!(matches!(moved, Err(CommandError::Locked(_))));
}

#[test]
fn renumber_follows_the_area_series_and_the_loop() {
    let mut p = plant();
    assert_eq!(
        run(
            &mut p,
            EditCommand::SetArea {
                area: area("200", at(-100.0, -100.0), at(2000.0, 1000.0))
            }
        ),
        Ok(())
    );
    let id = ElementId::new("area-200");
    assert_eq!(
        run(
            &mut p,
            EditCommand::RenumberArea {
                area_id: id.clone()
            }
        ),
        Ok(())
    );
    let tags: Vec<&str> = p.project.equipment.iter().map(|e| e.tag.as_str()).collect();
    assert_eq!(tags, ["TK-201", "TK-202"]);
    assert_eq!(
        p.project.sensors[0].tag, "TT-201",
        "el lazo sigue al equipo"
    );
    assert!(
        run(&mut p, EditCommand::RenumberArea { area_id: id }).is_err(),
        "ya está"
    );
    assert_eq!(
        p.execute(Command::Undo, user("admin"), Timestamp::UNIX_EPOCH)
            .map(|_| ()),
        Ok(())
    );
    assert_eq!(p.project.equipment[0].tag, "TK-101");
    assert_eq!(p.project.sensors[0].tag, "TT-101");
}

#[test]
fn signals_need_both_ends() {
    let mut p = plant();
    let line = |to: &str| SignalLine {
        id: ElementId::new("senal-001"),
        from: ElementId::new("tt-101"),
        to: ElementId::new(to),
        kind: SignalKind::Electric,
    };
    assert!(
        run(
            &mut p,
            EditCommand::SetSignal {
                signal: Box::new(line("nada"))
            }
        )
        .is_err()
    );
    assert!(
        run(
            &mut p,
            EditCommand::SetSignal {
                signal: Box::new(line("tt-101"))
            }
        )
        .is_err()
    );
    assert_eq!(
        run(
            &mut p,
            EditCommand::SetSignal {
                signal: Box::new(line("tk-102"))
            }
        ),
        Ok(())
    );
    assert_eq!(
        crate::drawing::legend(&p.project)
            .iter()
            .filter(|r| r.symbol == "línea discontinua")
            .count(),
        1
    );
    let mut sheet = p.project.drawing.sheet.clone();
    sheet.scale = 0;
    assert!(
        run(
            &mut p,
            EditCommand::SetSheet {
                sheet: Box::new(sheet)
            }
        )
        .is_err()
    );
}

#[test]
fn an_equipment_put_in_an_area_by_hand_ignores_its_position_until_released() {
    let mut p = plant();
    for (code, a, b) in [
        ("200", at(-100.0, -100.0), at(5000.0, 5000.0)),
        ("300", at(9000.0, 9000.0), at(9500.0, 9500.0)),
    ] {
        assert_eq!(
            run(
                &mut p,
                EditCommand::SetArea {
                    area: area(code, a, b)
                }
            ),
            Ok(())
        );
    }
    let tk = p.project.equipment[0].clone();
    let code = |p: &Plant| p.project.area_of(&tk).map(|a| a.code.clone());
    assert_eq!(code(&p).as_deref(), Some("200"));
    let put = |area: Option<&str>| EditCommand::AssignArea {
        equipment_id: tk.id.clone(),
        area_id: area.map(|c| ElementId::new(format!("area-{c}"))),
    };
    assert_eq!(run(&mut p, put(Some("300"))), Ok(()));
    assert_eq!(code(&p).as_deref(), Some("300"));
    assert!(run(&mut p, put(Some("999"))).is_err(), "área que no existe");
    assert_eq!(run(&mut p, put(None)), Ok(()));
    assert_eq!(code(&p).as_deref(), Some("200"));
    assert_eq!(
        p.execute(Command::Undo, user("admin"), Timestamp::UNIX_EPOCH)
            .map(|_| ()),
        Ok(())
    );
    assert_eq!(code(&p).as_deref(), Some("300"));
}

#[test]
fn anchoring_a_heater_follows_its_tank_and_undo_releases_it() {
    let mut p = Plant::new(
        crate::equipment::anchor::tests::with_loose_heater(),
        Timestamp::UNIX_EPOCH,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let anchor = |host: Option<&str>| EditCommand::Anchor {
        equipment_id: ElementId::new("eh-1"),
        host: host.map(ElementId::new),
    };
    assert!(run(&mut p, anchor(Some("tk-102"))).is_ok());
    assert!(run(&mut p, anchor(Some("eh-1"))).is_err(), "no a sí mismo");
    let e = p.project.equipment(&ElementId::new("eh-1")).cloned();
    assert_eq!(
        e.as_ref().and_then(|e| e.mounted_on.clone()),
        Some(ElementId::new("tk-102"))
    );
    assert!(
        e.and_then(|e| e.constraints).is_some(),
        "sigue al recipiente"
    );
    p.execute(Command::Undo, user("admin"), Timestamp::UNIX_EPOCH)
        .unwrap_or_else(|e| panic!("{e}"));
    let e = p.project.equipment(&ElementId::new("eh-1"));
    assert_eq!(e.and_then(|e| e.mounted_on.clone()), None);
    // Una bomba no se ancla a un recipiente.
    p.project.equipment[2].kind = crate::EquipmentKind::Pump;
    assert!(run(&mut p, anchor(Some("tk-101"))).is_err());
}

#[test]
fn placing_bank_symbols_creates_the_equipment_or_the_mark_and_undo_removes_it() {
    let mut p = plant();
    let place = |key: &str| EditCommand::PlaceSymbol {
        key: key.into(),
        position: at(2000.0, 2000.0),
    };
    assert!(run(&mut p, place("filtro-y")).is_ok());
    let e = p.project.equipment.last().cloned();
    let e = e.unwrap_or_else(|| panic!("sin equipo"));
    assert_eq!(e.tag, "STR-101");
    assert_eq!(e.kind, crate::EquipmentKind::Generic);
    assert_eq!(e.style.symbol.as_deref(), Some("filtro-y"));
    assert!(run(&mut p, place("valvula-globo")).is_ok());
    assert_eq!(
        p.project.equipment.last().map(|e| e.kind),
        Some(crate::EquipmentKind::Valve)
    );
    assert!(run(&mut p, place("falla-cierra")).is_ok());
    let note = p.project.drawing.annotations.last().cloned();
    assert_eq!(note.map(|a| a.text), Some("FC".into()));
    assert!(
        run(&mut p, place("tt")).is_err(),
        "un instrumento necesita dónde ir"
    );
    // Una resistencia soltada dentro de un tanque queda anclada a él.
    let tank = p.project.equipment[0].clone();
    let inside = EditCommand::PlaceSymbol {
        key: "resistencia".into(),
        position: at(tank.position.x + 50.0, tank.position.y + 200.0),
    };
    assert!(run(&mut p, inside).is_ok());
    let eh = p.project.equipment.last().cloned();
    assert!(eh.is_some_and(|e| e.mounted_on.is_some()));
    p.execute(Command::Undo, user("admin"), Timestamp::UNIX_EPOCH)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(run(&mut p, place("no-existe")).is_err());
    let n = p.project.equipment.len();
    p.execute(Command::Undo, user("admin"), Timestamp::UNIX_EPOCH)
        .unwrap_or_else(|e| panic!("{e}"));
    p.execute(Command::Undo, user("admin"), Timestamp::UNIX_EPOCH)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(p.project.equipment.len(), n - 1);
    assert!(p.project.drawing.annotations.is_empty());
}
