//! Manufactura en marcha (ADR 0012): disponibilidad contra la teoría, turnos, mantenimiento,
//! técnicos, OEE en el reporte y la configuración con deshacer.

use super::run_tests::{T0, id};
use super::*;
use crate::experiment::Summary;
use crate::manufacturing::{
    Basis, Calendar, Cause, FailureModel, Life, Manufacturing, PmPlan, Trigger,
};
use crate::test_support::{project, user};

fn plant(m: Manufacturing, seed: u64) -> Plant {
    let mut p = project();
    p.manufacturing = m;
    p.settings.simulation.seed = seed;
    match Plant::new(p, T0) {
        Ok(p) => p,
        Err(e) => panic!("{e}"),
    }
}

fn on(p: &mut Plant, e: &str) -> bool {
    let c = Command::TurnOn {
        equipment_id: id(e),
    };
    p.execute(c, user("operador"), T0).is_ok()
}

fn run(p: &mut Plant, hours: f64, dt: f64) {
    for _ in 0..(hours * 3600.0 / dt).round() as usize {
        p.tick(dt, Default::default(), T0);
    }
}

fn state(p: &Plant, e: &str) -> EquipmentState {
    p.project
        .equipment(&id(e))
        .map_or(EquipmentState::Off, |e| e.state)
}

fn fails(ttf: Life, ttr: Life) -> Manufacturing {
    Manufacturing {
        failures: vec![FailureModel {
            equipment_id: id("tk-101"),
            basis: Basis::Operating,
            ttf,
            ttr,
            enabled: true,
        }],
        ..Manufacturing::default()
    }
}

/// Parte del tiempo que no estuvo en falla.
fn availability(p: &Plant) -> f64 {
    let m = &p.manufacturing().machines[&id("tk-101")];
    1.0 - m.times.failure / m.times.total()
}

#[test]
fn fixed_mtbf_and_mttr_give_the_theory() {
    let mut p = plant(fails(Life::Fixed(10.0), Life::Fixed(1.0)), 1);
    assert!(on(&mut p, "tk-101"));
    run(&mut p, 110.0, 60.0);
    let a = availability(&p);
    assert!((a - 10.0 / 11.0).abs() < 0.005, "A = {a}");
    let m = &p.manufacturing().machines[&id("tk-101")];
    assert_eq!(m.failures, 10);
    assert_eq!(state(&p, "tk-101"), EquipmentState::On, "vuelve encendido");
    let failed = p
        .log()
        .all()
        .iter()
        .filter(|e| {
            matches!(
                e.kind,
                EventKind::Manufacturing(crate::event::ManufacturingEvent::Failed { .. })
            )
        })
        .count();
    assert_eq!(failed, 10);
    let pareto = crate::manufacturing::pareto(&p.manufacturing().downtime, 0.0, p.sim_time_s, None);
    assert_eq!(pareto[0].cause, Cause::Failure);
    assert!((pareto[0].hours - 10.0).abs() < 0.2);
}

#[test]
fn exponential_availability_is_inside_the_interval() {
    let values: Vec<f64> = (0..20)
        .map(|seed| {
            let mut p = plant(
                fails(
                    Life::Exponential { mean: 10.0 },
                    Life::Exponential { mean: 1.0 },
                ),
                seed,
            );
            assert!(on(&mut p, "tk-101"));
            run(&mut p, 400.0, 60.0);
            availability(&p)
        })
        .collect();
    let s = Summary::of(&values);
    let theory = 10.0 / 11.0;
    assert!(
        (s.mean - theory).abs() <= s.half_width,
        "{} ± {} no contiene {theory}",
        s.mean,
        s.half_width
    );
    // La misma semilla falla igual.
    let again = {
        let mut p = plant(
            fails(
                Life::Exponential { mean: 10.0 },
                Life::Exponential { mean: 1.0 },
            ),
            0,
        );
        on(&mut p, "tk-101");
        run(&mut p, 400.0, 60.0);
        availability(&p)
    };
    assert_eq!(again, values[0]);
}

#[test]
fn off_shift_cannot_work_and_comes_back_on() {
    let mut cal = Calendar::office(id("cal-001"), "Oficina");
    cal.breaks.clear();
    cal.members.push(id("tk-101"));
    let m = Manufacturing {
        calendars: vec![cal],
        ..Manufacturing::default()
    };
    let mut p = plant(m, 1); // lunes 08:00
    assert!(on(&mut p, "tk-101"));
    run(&mut p, 9.5, 60.0); // 17:30
    assert_eq!(state(&p, "tk-101"), EquipmentState::OffShift);
    assert!(!on(&mut p, "tk-101"), "fuera de turno no enciende");
    run(&mut p, 15.0, 60.0); // martes 08:30
    assert_eq!(
        state(&p, "tk-101"),
        EquipmentState::On,
        "vuelve como estaba"
    );
    let st = &p.stats().equipment[&id("tk-101")];
    assert!((st.share(EquipmentState::OffShift) - 15.0 / 24.5).abs() < 0.01);
}

#[test]
fn a_process_with_a_calendar_does_not_serve_off_shift() {
    use crate::sequence::{Distribution, Next, Sequence, Step, StepKind};
    let mut create = Step::new("n1", StepKind::Create, "Pedido");
    create.params.count = 50;
    create.params.interarrival = Some(Distribution::Fixed(600.0));
    create.next = Next::To(id("n2"));
    let mut serve = Step::new("n2", StepKind::Module, "Atender");
    serve.params.capacity = 1;
    serve.params.duration = Some(Distribution::Fixed(300.0));
    serve.next = Next::To(id("n3"));
    let mut out = Step::new("n3", StepKind::Dispose, "Salida");
    out.next = Next::End;
    let mut cal = Calendar::office(id("cal-001"), "Turno");
    cal.breaks.clear();
    cal.shifts[0].span.end_h = 10.0; // 08:00 a 10:00
    cal.members.push(id("n2"));
    let mut p = project();
    p.sequences = vec![Sequence {
        id: id("sq"),
        name: "Pedidos".into(),
        steps: vec![create, serve, out],
        start: None,
    }];
    p.manufacturing.calendars = vec![cal];
    let mut p = match Plant::new(p, T0) {
        Ok(p) => p,
        Err(e) => panic!("{e}"),
    };
    let start = Command::StartSequence {
        sequence_id: id("sq"),
    };
    assert!(p.execute(start, user("supervisor"), T0).is_ok());
    run(&mut p, 2.0, 10.0);
    let busy = |p: &Plant| p.run().map_or(0.0, |r| r.stats[1].busy_s);
    let by_ten = busy(&p);
    assert!(by_ten >= 3000.0, "en turno sí atiende: {by_ten}");
    run(&mut p, 6.0, 10.0); // hasta las 16:00
    assert!(busy(&p) <= by_ten + 300.0, "fuera de turno no atiende más");
}

#[test]
fn preventive_maintenance_stops_renews_and_waits_for_the_technician() {
    let m = Manufacturing {
        technicians: 1,
        failures: vec![
            FailureModel {
                equipment_id: id("tk-101"),
                basis: Basis::Calendar,
                ttf: Life::Fixed(5.0),
                ttr: Life::Fixed(2.0),
                enabled: true,
            },
            FailureModel {
                equipment_id: id("tk-102"),
                basis: Basis::Calendar,
                ttf: Life::Fixed(5.0),
                ttr: Life::Fixed(2.0),
                enabled: true,
            },
        ],
        plans: vec![PmPlan {
            id: id("pm-001"),
            name: "Limpieza".into(),
            equipment_id: id("tk-101"),
            trigger: Trigger::Calendar { every_h: 3.0 },
            duration_h: 1.0,
            stops: true,
            renews: true,
            enabled: true,
        }],
        ..Manufacturing::default()
    };
    let mut p = plant(m, 1);
    run(&mut p, 3.5, 60.0);
    assert_eq!(state(&p, "tk-101"), EquipmentState::Maintenance);
    run(&mut p, 1.0, 60.0);
    assert_eq!(state(&p, "tk-101"), EquipmentState::Off);
    // TK-102 falla a las 5 h y tiene al técnico 2 h; TK-101 se renovó a las 4 h y no falla.
    run(&mut p, 1.5, 60.0); // 6 h
    assert_eq!(state(&p, "tk-102"), EquipmentState::Fault);
    assert_eq!(state(&p, "tk-101"), EquipmentState::Off);
    // A las 6 h toca otra vez el preventivo de TK-101, pero el técnico está en TK-102.
    run(&mut p, 0.5, 60.0);
    assert_eq!(
        state(&p, "tk-101"),
        EquipmentState::Off,
        "espera al técnico"
    );
    run(&mut p, 1.5, 60.0); // 8 h: TK-102 reparado, el técnico pasa al preventivo
    assert_eq!(state(&p, "tk-102"), EquipmentState::Off);
    assert_eq!(state(&p, "tk-101"), EquipmentState::Maintenance);
    let r = crate::stats::report(&p, None);
    assert_eq!(r.value("oee/tk-102/fallas"), Some(1.0));
    assert!(
        r.value("oee/tk-101/paro_mantenimiento")
            .is_some_and(|h| h > 0.9)
    );
}

#[test]
fn settings_are_checked_need_permission_and_undo() {
    let mut p = plant(Manufacturing::default(), 1);
    let set = |m: Manufacturing| {
        Command::Edit(crate::command::EditCommand::SetManufacturing {
            manufacturing: Box::new(m),
        })
    };
    let bad = fails(Life::Fixed(0.0), Life::Fixed(1.0));
    assert!(p.execute(set(bad), user("supervisor"), T0).is_err());
    let good = fails(Life::Fixed(10.0), Life::Fixed(1.0));
    assert!(p.execute(set(good.clone()), user("supervisor"), T0).is_ok());
    assert_eq!(p.project.manufacturing, good);
    assert!(p.execute(Command::Undo, user("supervisor"), T0).is_ok());
    assert!(p.project.manufacturing.is_empty());
}
