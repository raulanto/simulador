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

#[test]
fn formulas_evaluate_with_the_plant() {
    let mut p = crate::test_support::project();
    p.formulas.variables.push(crate::formula::Formula::new(
        ElementId::new("v-1"),
        "doble",
        "=2*21",
    ));
    assert!(matches!(
        parse("formula =PROMEDIO(1; 2)", &p),
        Ok(Request::Formula(e)) if e == "=PROMEDIO(1; 2)"
    ));
    assert!(matches!(parse(" =1+1", &p), Ok(Request::Formula(e)) if e == "=1+1"));
    assert!(matches!(
        parse("fórmula", &p),
        Err(ConsoleError::Missing(_))
    ));
    assert!(matches!(parse("variable DOBLE", &p), Ok(Request::Variable(Some(n))) if n == "doble"));
    assert!(matches!(
        parse("variable nada", &p),
        Err(ConsoleError::Invalid(_))
    ));
    let Ok(plant) = crate::plant::Plant::new(p, jiff::Timestamp::UNIX_EPOCH) else {
        panic!("planta")
    };
    assert_eq!(super::formula_answer(&plant, "=doble/2"), "=doble/2 → 21");
    assert!(super::formula_answer(&plant, "=1/0").contains("#DIV/0!: división entre cero"));
    let v = super::variable_answer(&plant, Some("doble"));
    assert_eq!(v[0], "doble = 42");
    assert_eq!(v.last().map(String::as_str), Some("Nadie la usa"));
}

#[test]
fn manufacturing_orders() {
    let mut p = crate::test_support::store_project();
    assert!(matches!(parse("oee", &p), Ok(Request::Oee(None))));
    assert!(matches!(parse("oee TK-101", &p), Ok(Request::Oee(Some(id))) if id == "tk-101"));
    assert!(parse("oee XX-1", &p).is_err());
    assert!(matches!(
        parse("mantenimiento", &p),
        Ok(Request::Maintenance)
    ));
    assert!(parse("mantenimiento hacer pm-001", &p).is_err());
    p.manufacturing.plans.push(crate::manufacturing::PmPlan {
        id: crate::ElementId::new("pm-001"),
        name: "Limpieza".into(),
        equipment_id: crate::ElementId::new("tk-101"),
        trigger: Default::default(),
        duration_h: 1.0,
        stops: true,
        renews: true,
        enabled: true,
    });
    assert!(matches!(
        parse("mantenimiento hacer limpieza", &p),
        Ok(Request::Run(crate::Command::RunMaintenance { .. }))
    ));
    let plant =
        crate::plant::Plant::new(p, jiff::Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"));
    let lines = super::maintenance_answer(&plant);
    assert!(lines[0].starts_with("día 1, lunes 08:00"), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("Limpieza")));
    assert!(super::oee_answer(&plant, None)[0].starts_with("Sin datos"));
}

#[test]
fn costs_orders() {
    let p = crate::test_support::store_project();
    assert!(matches!(parse("costos", &p), Ok(Request::Costs(None))));
    assert!(matches!(parse("costos lote", &p), Ok(Request::Costs(Some(l))) if l == "lote"));
    assert!(parse("costos lote B-9999", &p).is_err());
    let plant =
        crate::plant::Plant::new(p, jiff::Timestamp::UNIX_EPOCH).unwrap_or_else(|e| panic!("{e}"));
    let lines = super::cost_answer(&plant, None);
    assert!(lines[0].starts_with("Corrida: $0.00 MXN"), "{lines:?}");
    assert_eq!(
        super::cost_answer(&plant, Some("lote")),
        vec!["No hay lotes de producción".to_string()]
    );
}
