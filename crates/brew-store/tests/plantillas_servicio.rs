//! Plantillas de servicio (fase H): el banco y urgencias abren sin problemas, corren su
//! experimento corto con todas sus variables, y el banco sin abandono da lo de la M/M/3.

use brew_core::experiment::{ResponseKind, Summary};
use brew_core::{Command, Plant, Project, UserId};

fn load(file: &str) -> Project {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../projects")
        .join(file);
    brew_store::load(path).unwrap_or_else(|e| panic!("{file}: {e}"))
}

/// Una réplica del experimento de la plantilla: `hours` medidas tras `warm_h`.
fn replica(p: &Project, k: u32, warm_h: f64, hours: f64) -> brew_core::stats::Report {
    let Some(e) = p.experiments.list.first() else {
        panic!("sin experimento")
    };
    let mut p = p.clone();
    p.settings.simulation.seed = e.seed(k);
    let t0 = jiff::Timestamp::UNIX_EPOCH;
    let mut plant = Plant::new(p, t0).unwrap_or_else(|e| panic!("{e}"));
    if let Some(seq) = e.start_sequence.clone() {
        let start = Command::StartSequence { sequence_id: seq };
        if let Err(e) = plant.execute(start, UserId("admin".into()), t0) {
            panic!("{e}")
        }
    }
    for s in 0..((warm_h + hours) * 3600.0) as u32 {
        if f64::from(s) == warm_h * 3600.0 {
            plant.reset_stats();
        }
        plant.tick(1.0, Default::default(), t0);
    }
    brew_core::stats::report(&plant, None)
}

#[test]
fn both_open_clean_and_run_their_experiment() {
    for file in ["plantilla-banco.brew.json", "plantilla-urgencias.brew.json"] {
        let p = load(file);
        assert_eq!(p.schema, brew_core::SCHEMA_VERSION);
        let Some(e) = p.experiments.list.first() else {
            panic!("{file}: sin experimento")
        };
        assert_eq!(
            brew_core::experiment::problems(&p, e),
            Vec::<String>::new(),
            "{file}"
        );
        assert!(!p.stage_defs.is_empty() && !p.equipment.is_empty() && !p.drawing.areas.is_empty());
        assert!(p.formulas.variables.iter().all(|f| f.kpi));
        let r = replica(&p, 1, 0.5, 2.0);
        for v in &e.responses {
            if let ResponseKind::Statistic { key, .. } = v
                && !key.ends_with("/perdidas")
            {
                assert!(r.value(key).is_some(), "{file}: falta {key}");
            }
        }
        // En urgencias alguien se cansa de esperar consulta o nadie; en el banco con ρ ≈ 0,83
        // y paciencia de 15 min, alguien se va.
        if file.contains("banco") {
            assert!(r.value("cola/cajas/perdidas").unwrap_or(0.0) > 0.0);
        }
    }
}

#[test]
fn the_bank_without_abandonment_is_an_mm3() {
    // λ = 1/60 s, μ = 1/150 s, c = 3: a = 2,5, ρ = 0,833, Erlang C = 0,702, Wq = 210,7 s.
    let mut p = load("plantilla-banco.brew.json");
    for s in &mut p.sequences[0].steps {
        s.params.queue_limit = None;
        s.params.patience = None;
    }
    let (a, c) = (2.5_f64, 3.0_f64);
    let top = a.powi(3) / 6.0 * c / (c - a);
    let erlang = top / (1.0 + a + a * a / 2.0 + top);
    let wq = erlang / (c / 150.0 - 1.0 / 60.0);
    let reports: Vec<_> = (1..=6).map(|k| replica(&p, k, 2.0, 20.0)).collect();
    let of = |key: &str| {
        Summary::of(
            &reports
                .iter()
                .filter_map(|r| r.value(key))
                .collect::<Vec<_>>(),
        )
    };
    let (w, rho) = (of("cola/cajas/espera"), of("rec/cajas/uso"));
    println!(
        "Wq {:.1} ± {:.1} (teoría {wq:.1}) · ρ {:.2} ± {:.2} (teoría 83,33)",
        w.mean, w.half_width, rho.mean, rho.half_width
    );
    assert!((rho.mean - 100.0 * a / c).abs() <= rho.half_width + 1.0);
    assert!((w.mean - wq).abs() <= w.half_width + 20.0);
}
