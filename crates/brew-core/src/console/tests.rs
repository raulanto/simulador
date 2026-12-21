//! Pruebas del intérprete de órdenes.

use super::*;
use crate::Sequence;
use crate::Stage;
use crate::test_support::project;

#[test]
fn turns_equipment_on_by_tag_in_any_case() {
    let p = project();
    let Ok(Request::Run(Command::TurnOn { equipment_id })) = parse("Encender tk-101", &p) else {
        panic!("debió encender");
    };
    assert_eq!(
        p.equipment(&equipment_id).map(|e| e.tag.as_str()),
        Some("TK-101")
    );
}

#[test]
fn reports_unknown_tags_and_orders() {
    let p = project();
    assert_eq!(
        parse("apagar XX-9", &p),
        Err(ConsoleError::UnknownTag("XX-9".into()))
    );
    assert_eq!(
        parse("volar", &p),
        Err(ConsoleError::Unknown("volar".into()))
    );
    assert_eq!(
        parse("encender", &p),
        Err(ConsoleError::Missing("el equipo"))
    );
}

#[test]
fn parses_stage_sim_and_stop() {
    let p = project();
    assert_eq!(
        parse("etapa forzar e3", &p),
        Ok(Request::Run(Command::ForceStage {
            stage: Stage::E3Lautering
        }))
    );
    assert_eq!(
        parse("sim velocidad x10", &p),
        Ok(Request::Sim(SimRequest::Speed(10)))
    );
    assert!(parse("sim velocidad 7", &p).is_err());
    assert_eq!(parse("paro", &p), Ok(Request::Run(Command::EmergencyStop)));
}

#[test]
fn starts_a_sequence_by_its_full_name() {
    let mut p = project();
    p.sequences.push(Sequence {
        id: ElementId::new("coccion"),
        name: "Cocción completa".into(),
        steps: vec![],
        start: None,
    });
    let seq = &p.sequences[0];
    let line = format!("secuencia iniciar {}", seq.name.to_uppercase());
    assert_eq!(
        parse(&line, &p),
        Ok(Request::Run(Command::StartSequence {
            sequence_id: seq.id.clone()
        }))
    );
}

#[test]
fn completes_orders_and_tags() {
    let p = project();
    assert_eq!(complete("enc", &p).as_deref(), Some("encender "));
    assert_eq!(
        complete("encender tk-10", &p),
        None,
        "dos ollas empiezan así"
    );
    assert_eq!(complete("leer tt", &p).as_deref(), Some("leer TT-101 "));
}

#[test]
fn parses_store_batch_and_user_orders() {
    use crate::materials::InventoryCommand;
    let p = crate::test_support::store_project();
    let Ok(Request::Run(Command::Inventory(InventoryCommand::Receive {
        material_id,
        quantity,
        expires,
        location,
        ..
    }))) = parse(
        "recibir MALTA 25 MB-1 F-9 caduca 2027-05-01 en Bodega A",
        &p,
    )
    else {
        panic!("debió recibir");
    };
    assert_eq!(
        (material_id.0.as_str(), quantity, location.as_str()),
        ("malta", 25.0, "Bodega A")
    );
    assert_eq!(
        expires.map(|d| d.to_string()).as_deref(),
        Some("2027-05-01")
    );
    assert!(matches!(
        parse("lote crear pale ale 20 l", &p),
        Ok(Request::Run(Command::Batch(_)))
    ));
    assert_eq!(
        parse("usuario Supervisor", &p),
        Ok(Request::User(Some(UserId("supervisor".into()))))
    );
    assert!(matches!(
        parse("autorizar s-001 rechazar", &p),
        Ok(Request::Run(Command::Auth(_)))
    ));
    assert_eq!(
        parse("ajustar L-9 1 x", &p),
        Err(ConsoleError::UnknownTag("L-9".into()))
    );
}
