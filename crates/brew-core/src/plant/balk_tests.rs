//! Abandono y renuncia en la fila de un Process (fase H): una M/M/1/K pierde lo que dice la
//! teoría, y la paciencia fija saca a quien espera de más
//! por la rama «No».

use super::run_tests::{T0, id};
use super::*;
use crate::experiment::Summary;
use crate::sequence::{Distribution, Next, Sequence, Step, StepKind};
use crate::stats::report;
use crate::test_support::{store_project, user};

/// Create → Process (capacidad 1, fila y paciencia dadas) → Dispose; «No» va a un Record.
fn line(
    n: u32,
    arrive: Distribution,
    serve: Distribution,
    limit: Option<u32>,
    patience: Option<Distribution>,
) -> Sequence {
    let mut create = Step::new("n1", StepKind::Create, "Cliente");
    create.params.count = n;
    create.params.interarrival = Some(arrive);
    create.next = Next::To(id("n2"));
    let mut desk = Step::new("n2", StepKind::Module, "Caja");
    desk.params.capacity = 1;
    desk.params.duration = Some(serve);
    desk.params.queue_limit = limit;
    desk.params.patience = patience;
    desk.next = Next::To(id("n3"));
    desk.fail_to = Some(id("n4"));
    let mut out = Step::new("n3", StepKind::Dispose, "Atendido");
    out.next = Next::End;
    let mut lost = Step::new("n4", StepKind::Record, "Perdido");
    lost.next = Next::End;
    Sequence {
        id: id("sq-q"),
        name: "Fila".into(),
        steps: vec![create, desk, out, lost],
        start: None,
    }
}

fn run(seq: &Sequence, seed: u64) -> Plant {
    let mut p = store_project();
    p.settings.simulation.seed = seed;
    p.sequences = vec![seq.clone()];
    let mut plant = Plant::new(p, T0).unwrap_or_else(|e| panic!("{e}"));
    let start = Command::StartSequence {
        sequence_id: id("sq-q"),
    };
    assert!(plant.execute(start, user("supervisor"), T0).is_ok());
    let mut t = 0.0;
    while plant.run().is_some_and(|r| !r.status.is_over()) {
        plant.tick(1.0, Default::default(), T0);
        t += 1.0;
        assert!(t < 1e7, "la fila no termina");
    }
    plant
}

#[test]
fn mm1k_loses_what_the_theory_says() {
    // ρ = 0,6, K = 3 (uno atendido y dos en la fila): P_K = (1 − ρ)ρ³ / (1 − ρ⁴) = 9,93 %.
    let rho: f64 = 0.6;
    let pk = (1.0 - rho) * rho.powi(3) / (1.0 - rho.powi(4));
    let seq = line(
        800,
        Distribution::Exponential { mean: 100.0 },
        Distribution::Exponential { mean: 60.0 },
        Some(2),
        None,
    );
    let reports: Vec<_> = (1..=8)
        .map(|s| report(&run(&seq, s), Some(&id("sq-q"))))
        .collect();
    let lost: Vec<f64> = reports
        .iter()
        .filter_map(|r| r.value("cola/n2/perdidas"))
        .collect();
    assert_eq!(lost.len(), 8);
    let s = Summary::of(&lost);
    println!(
        "perdidas {:.2} ± {:.2} %, teoría {:.2} %",
        s.mean,
        s.half_width,
        100.0 * pk
    );
    assert!((s.mean - 100.0 * pk).abs() <= s.half_width + 1.0);
    for r in &reports {
        assert!(r.value("cola/n2/abandonos").unwrap_or(0.0) > 0.0);
        assert_eq!(r.value("cola/n2/renuncias"), Some(0.0));
    }
}

#[test]
fn fixed_patience_sends_the_tired_ones_down_the_no_branch() {
    // Llegan 5 cada 10 s, el servicio tarda 1000 s y la paciencia es 50 s: la primera se
    // atiende y las otras cuatro renuncian, cada una a los 50 s de formarse.
    let seq = line(
        5,
        Distribution::Fixed(10.0),
        Distribution::Fixed(1000.0),
        None,
        Some(Distribution::Fixed(50.0)),
    );
    let plant = run(&seq, 1);
    let r = report(&plant, Some(&id("sq-q")));
    assert_eq!(r.value("cola/n2/renuncias"), Some(4.0));
    assert_eq!(r.value("cola/n2/abandonos"), Some(0.0));
    assert_eq!(r.value("cola/n2/perdidas"), Some(80.0));
    let stats = plant.run().map(|r| r.stats.clone()).unwrap_or_default();
    assert_eq!(stats.get(3).map(|s| s.record), Some(4.0));
    // La espera es la de las atendidas: la primera no esperó.
    assert_eq!(r.value("cola/n2/espera"), Some(0.0));
}
