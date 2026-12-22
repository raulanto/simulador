//! Estadísticas contra la teoría de colas (ADR 0008): una M/M/1 con varias réplicas da Wq, W,
//! Lq, L y la utilización de la teoría dentro de su intervalo, cumple la ley de Little, y un
//! servicio fijo da la utilización exacta.

use super::run_tests::{T0, id};
use super::*;
use crate::experiment::Summary;
use crate::sequence::{Distribution, Next, Sequence, Step, StepKind};
use crate::stats::report;
use crate::test_support::{store_project, user};

/// Create con llegadas `arrive` → Process de capacidad 1 con servicio `serve` → Dispose.
fn queue(n: u32, arrive: Distribution, serve: Distribution) -> Sequence {
    let mut create = Step::new("n1", StepKind::Create, "Cliente");
    create.params.count = n;
    create.params.interarrival = Some(arrive);
    create.next = Next::To(id("n2"));
    let mut serve_step = Step::new("n2", StepKind::Module, "Servidor");
    serve_step.params.capacity = 1;
    serve_step.params.duration = Some(serve);
    serve_step.next = Next::To(id("n3"));
    let mut out = Step::new("n3", StepKind::Dispose, "Salida");
    out.next = Next::End;
    Sequence {
        id: id("sq-q"),
        name: "Cola".into(),
        steps: vec![create, serve_step, out],
        start: None,
    }
}

/// Una réplica: `warm_s` sin medir y luego hasta que salen todos. Devuelve el reporte.
fn replica(seq: &Sequence, seed: u64, dt: f64, warm_s: f64) -> crate::stats::Report {
    report(
        &replica_plant(seq, seed, dt, warm_s, store_project()),
        Some(&id("sq-q")),
    )
}

fn replica_plant(seq: &Sequence, seed: u64, dt: f64, warm_s: f64, mut p: Project) -> Plant {
    p.settings.simulation.seed = seed;
    p.sequences = vec![seq.clone()];
    let mut plant = match Plant::new(p, T0) {
        Ok(plant) => plant,
        Err(e) => panic!("{e}"),
    };
    let start = Command::StartSequence {
        sequence_id: id("sq-q"),
    };
    assert!(plant.execute(start, user("supervisor"), T0).is_ok());
    let mut t = 0.0;
    let mut warmed = false;
    while plant.run().is_some_and(|r| !r.status.is_over()) {
        plant.tick(dt, Default::default(), T0);
        t += dt;
        if !warmed && t >= warm_s {
            plant.reset_stats();
            warmed = true;
        }
        assert!(t < 1e7, "la cola no termina");
    }
    plant
}

#[test]
fn mm1_idle_cost_follows_the_utilization() {
    // ρ = 0,6: el servidor pasa ~40 % ocioso; a 10 por hora ocioso y 50 ocupado, el ocio
    // cuesta (1 − ρ) h × 10 y lo ocupado ρ h × 50 (ADR 0011).
    use crate::cost::{Concept, CostSettings, ResourceRate, run_cost};
    let seq = queue(
        400,
        Distribution::Exponential { mean: 100.0 },
        Distribution::Exponential { mean: 60.0 },
    );
    let mut p = store_project();
    p.costs = CostSettings {
        resources: vec![ResourceRate {
            resource_id: id("n2"),
            busy_per_h: 50.0.into(),
            idle_per_h: 10.0.into(),
            per_use: 0.5.into(),
        }],
        ..CostSettings::default()
    };
    let plant = replica_plant(&seq, 3, 2.0, 0.0, p);
    let r = run_cost(&plant);
    let rho = report(&plant, None).value("rec/n2/uso").unwrap_or(0.0) / 100.0;
    assert!((0.5..0.7).contains(&rho), "ρ medida {rho}");
    let line = |c: Concept| {
        r.lines
            .iter()
            .filter(|l| l.subject == "Servidor" && l.concept == c)
            .map(|l| l.amount)
            .sum::<f64>()
    };
    assert!((line(Concept::ResourceIdle) - (1.0 - rho) * r.hours * 10.0).abs() < 1e-6);
    assert!((line(Concept::ResourceBusy) - rho * r.hours * 50.0).abs() < 1e-6);
    assert!(
        (line(Concept::ResourceUse) - 400.0 * 0.5).abs() < 1e-6,
        "400 usos"
    );
}

fn summary(reports: &[crate::stats::Report], key: &str) -> Summary {
    let xs: Vec<f64> = reports.iter().filter_map(|r| r.value(key)).collect();
    Summary::of(&xs)
}

/// `theory` cae en el IC 95 % de las réplicas, con un margen por el paso de tiempo.
fn holds(s: &Summary, theory: f64, slack: f64, what: &str) {
    let gap = (s.mean - theory).abs();
    assert!(
        gap <= s.half_width + slack,
        "{what}: media {:.3} ± {:.3}, teoría {theory:.3}",
        s.mean,
        s.half_width
    );
}

#[test]
fn mm1_matches_the_theory_and_littles_law() {
    // λ = 1/100 s, μ = 1/60 s, ρ = 0,6: Wq = 90 s, W = 150 s, Lq = 0,9, L = 1,5.
    let seq = queue(
        600,
        Distribution::Exponential { mean: 100.0 },
        Distribution::Exponential { mean: 60.0 },
    );
    let reports: Vec<_> = (1..=8).map(|s| replica(&seq, s, 2.0, 3000.0)).collect();
    let wq = summary(&reports, "cola/n2/espera");
    let w = summary(&reports, "ent/Cliente/lead");
    let lq = summary(&reports, "cola/n2/largo");
    let l = summary(&reports, "ent/sistema/wip");
    let rho = summary(&reports, "rec/n2/uso");
    let rate = summary(&reports, "ent/Cliente/por_hora");
    println!(
        "Wq {:.2}±{:.2} W {:.2}±{:.2} Lq {:.3}±{:.3} L {:.3}±{:.3} ρ {:.2}±{:.2} λ {:.2}",
        wq.mean,
        wq.half_width,
        w.mean,
        w.half_width,
        lq.mean,
        lq.half_width,
        l.mean,
        l.half_width,
        rho.mean,
        rho.half_width,
        rate.mean
    );
    // El paso de 2 s suma hasta un paso por nodo a cada entidad.
    holds(&wq, 90.0, 4.0, "Wq");
    holds(&w, 150.0, 6.0, "W");
    holds(&lq, 0.9, 0.05, "Lq");
    holds(&l, 1.5, 0.08, "L");
    holds(&rho, 60.0, 2.0, "utilización %");
    // Ley de Little en cada réplica: L = λ W.
    for r in &reports {
        let (l, w, per_h) = (
            r.value("ent/sistema/wip").unwrap_or(0.0),
            r.value("ent/Cliente/lead").unwrap_or(0.0),
            r.value("ent/Cliente/por_hora").unwrap_or(0.0),
        );
        let little = per_h / 3600.0 * w;
        assert!((l - little).abs() / l < 0.08, "L {l:.3}, λW {little:.3}");
    }
}

#[test]
fn fixed_service_gives_the_exact_utilization_and_no_queue() {
    // Llegan cada 100 s y se atienden en 40 s: 40 % ocupado, nadie espera.
    let seq = queue(50, Distribution::Fixed(100.0), Distribution::Fixed(40.0));
    let r = replica(&seq, 1, 1.0, 0.0);
    let busy = r.value("rec/n2/uso").unwrap_or(0.0);
    assert!((busy - 40.0).abs() < 1.0, "{busy}");
    assert_eq!(r.value("cola/n2/espera"), Some(0.0));
    assert_eq!(r.value("ent/Cliente/salidas"), Some(50.0));
    let va = r.value("ent/Cliente/va").unwrap_or(0.0);
    assert!((va - 40.0).abs() <= 1.0, "VA {va}");
}

#[test]
fn md1_waits_half_of_the_mm1() {
    // Servicio fijo de 60 s, ρ = 0,6: Wq = ρ / (2μ(1 − ρ)) = 45 s (Pollaczek–Khinchine).
    let seq = queue(
        600,
        Distribution::Exponential { mean: 100.0 },
        Distribution::Fixed(60.0),
    );
    let reports: Vec<_> = (1..=8).map(|s| replica(&seq, s, 2.0, 3000.0)).collect();
    holds(&summary(&reports, "cola/n2/espera"), 45.0, 4.0, "Wq M/D/1");
}
