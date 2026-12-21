//! Fallas de instrumento simuladas: diagnóstico NE 107, alerta de diagnóstico y ruta segura de
//! los interbloqueos ante una lectura no confiable.

use super::run_tests::{id, kinds, plant_with, run, state, tick};
use super::*;
use crate::alert::AlertSource;
use crate::interlock::BadSignal;
use crate::sensor::{Ne107, SensorFault};

fn fault(p: &mut Plant, f: Option<SensorFault>) {
    let cmd = Command::SetSensorFault {
        sensor_id: id("tt-101"),
        fault: f,
    };
    assert_eq!(run(p, cmd), Ok(()));
}

#[test]
fn open_loop_is_ne_107_failure_and_trips_the_interlock_safely() {
    let mut p = plant_with(vec![], vec![]);
    tick(&mut p, 20.0);
    assert_eq!(p.diagnosis(&id("tt-101")).status, Ne107::Ok);
    assert_eq!(
        p.diagnosis(&id("tt-101")).ma.map(|ma| (ma * 10.0).round()),
        Some(67.0)
    );
    let on = Command::TurnOn {
        equipment_id: id("eh-101"),
    };
    assert_eq!(run(&mut p, on.clone()), Ok(()));
    fault(&mut p, Some(SensorFault::OpenLoop));
    assert!(matches!(
        kinds(&p).last(),
        Some(EventKind::SensorFaultSet {
            fault: Some(SensorFault::OpenLoop)
        })
    ));
    tick(&mut p, 20.0);
    let d = p.diagnosis(&id("tt-101"));
    assert_eq!((d.status, d.ma), (Ne107::Failure, Some(0.0)));
    assert!(
        p.readings().get(&id("tt-101")).is_none(),
        "no confiable: fuera de las lecturas"
    );
    assert!(
        p.reading_or_raw(&id("tt-101")).is_some(),
        "pero se puede mostrar"
    );
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Blocked));
    let raised = p
        .alerts()
        .all()
        .iter()
        .find(|a| a.source == AlertSource::Diagnostic(Ne107::Failure));
    assert!(raised.is_some_and(|a| a.severity == Severity::Critical));
    assert!(
        run(&mut p, on).is_err(),
        "no enciende con la lectura en falla"
    );
    fault(&mut p, None);
    tick(&mut p, 20.0);
    assert_eq!(p.diagnosis(&id("tt-101")).status, Ne107::Ok);
    assert_eq!(state(&p, "eh-101"), Some(EquipmentState::Off));
}

#[test]
fn ignore_path_bypasses_only_the_bad_sensor() {
    let mut p = plant_with(vec![], vec![]);
    p.project.interlocks[0].on_bad_signal = BadSignal::Ignore;
    tick(&mut p, 20.0);
    fault(&mut p, Some(SensorFault::ShortCircuit));
    tick(&mut p, 20.0);
    assert!(p.diagnosis(&id("tt-101")).ma.is_some_and(|ma| ma >= 21.0));
    let on = Command::TurnOn {
        equipment_id: id("eh-101"),
    };
    assert_eq!(
        run(&mut p, on),
        Ok(()),
        "se ignora la condición del sensor en falla"
    );
}

#[test]
fn drift_only_asks_for_maintenance_and_faults_need_test_mode() {
    let mut p = plant_with(vec![], vec![]);
    fault(&mut p, Some(SensorFault::Drift));
    tick(&mut p, 20.0);
    let d = p.diagnosis(&id("tt-101"));
    assert_eq!(d.status, Ne107::MaintenanceRequired);
    assert!(p.readings().get(&id("tt-101")).is_some(), "M todavía vale");
    p.project.mode = crate::project::Mode::Real;
    let cmd = Command::SetSensorFault {
        sensor_id: id("tt-101"),
        fault: None,
    };
    assert!(run(&mut p, cmd).is_err());
}
