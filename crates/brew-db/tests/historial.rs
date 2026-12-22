//! Historial (ADR 0009): guardar y leer una corrida, la retención borra solo lo vencido, las
//! corridas de experimentos pasan a la base al guardar, el escritor en su hilo y el
//! rendimiento con 1 h simulada a paso de 1 s y 50 tags.

use brew_core::ElementId;
use brew_core::experiment::{Experiment, ExperimentRun};
use brew_core::history::{Aggregator, HistorySettings, MINUTE_S, Reducer};
use brew_db::history::{
    Aggregate, Batch, Historian, RunEvent, RunFilter, RunInfo, RunKind, Sample,
};
use brew_db::{DbError, Workspace};

const DAY_MS: i64 = 86_400_000;
const T0_MS: i64 = 1_767_225_600_000;

fn info(id: &str, project_id: &str, started_ms: i64) -> RunInfo {
    RunInfo {
        id: id.into(),
        project_id: project_id.into(),
        kind: RunKind::Interactive,
        scenario: "Interactiva".into(),
        experiment_id: None,
        experiment_run_id: None,
        replica: None,
        seed: 42,
        started_ms,
        engine: "prueba".into(),
        schema: 20,
    }
}

fn sample(tag: &str, t_s: f64, start_ms: i64, value: f64) -> Sample {
    Sample {
        tag: tag.into(),
        t_s,
        ts_ms: start_ms + (t_s * 1000.0) as i64,
        value,
        quality: "OK",
    }
}

fn minute(tag: &str, t_s: f64, start_ms: i64) -> Aggregate {
    Aggregate {
        tag: tag.into(),
        t_s,
        ts_ms: start_ms + (t_s * 1000.0) as i64,
        min: 1.0,
        max: 3.0,
        avg: 2.0,
        last: 3.0,
        n: 60,
    }
}

fn one_run(id: &str, project_id: &str, start_ms: i64) -> Vec<Batch> {
    vec![
        Batch::Begin(info(id, project_id, start_ms)),
        Batch::Samples {
            run_id: id.into(),
            project_id: project_id.into(),
            rows: (0..10).map(|t| sample("TT-101", t as f64, start_ms, 20.0 + t as f64)).collect(),
        },
        Batch::Aggregates {
            run_id: id.into(),
            project_id: project_id.into(),
            hour: false,
            rows: vec![minute("TT-101", 0.0, start_ms)],
        },
        Batch::Events {
            run_id: id.into(),
            rows: vec![RunEvent {
                seq: 1,
                t_s: 3.0,
                ts_ms: start_ms + 3000,
                source: "TT-101".into(),
                severity: "Warning".into(),
                message: "Alarma H, sin reconocer".into(),
                alarm: true,
            }],
        },
        Batch::Close {
            run_id: id.into(),
            ended_ms: start_ms + 10_000,
            sim_s: 10.0,
            report: Some(r#"[{"category":"Entidades","subject":"Sistema","metric":"WIP","key":"ent/sistema/wip","value":1.5,"unit":""}]"#.into()),
        },
    ]
}

#[test]
fn a_run_is_saved_and_read_back_and_retention_only_drops_what_expired() -> Result<(), DbError> {
    let mut ws = Workspace::in_memory()?;
    let pid = ws.projects(false)?[0].id.clone();
    let now = T0_MS + 40 * DAY_MS;
    ws.write_history(&one_run("vieja", &pid, T0_MS))?;
    ws.write_history(&one_run("nueva", &pid, now - DAY_MS))?;
    let runs = ws.runs(&pid, &RunFilter::default())?;
    assert_eq!(
        runs.iter().map(|r| r.info.id.as_str()).collect::<Vec<_>>(),
        ["nueva", "vieja"]
    );
    assert_eq!(runs[0].report[0].value, 1.5);
    assert_eq!(runs[0].sim_s, 10.0);
    let recent = RunFilter {
        since_ms: Some(now - 2 * DAY_MS),
        ..Default::default()
    };
    assert_eq!(ws.runs(&pid, &recent)?.len(), 1);
    let t = ws.run_trend("vieja", "TT-101", 0.0, 10.0)?;
    assert_eq!((t.points.len(), t.level), (10, "detalle"));
    assert_eq!(ws.run_events("vieja")?.len(), 1);
    assert!(ws.events_csv("vieja")?.contains("Alarma H"));
    assert!(ws.samples_csv("vieja")?.lines().count() == 11);
    let purged = ws.purge(&pid, &HistorySettings::default(), now)?;
    assert_eq!((purged.samples, purged.minutes, purged.hours), (10, 0, 0));
    // Sin detalle, la tendencia sale de los minutos.
    let t = ws.run_trend("vieja", "TT-101", 0.0, 10.0)?;
    assert_eq!((t.points.len(), t.level), (1, "minuto"));
    assert_eq!(ws.run_trend("nueva", "TT-101", 0.0, 10.0)?.points.len(), 10);
    assert!(ws.size_bytes()? > 0);
    Ok(())
}

#[test]
fn an_open_run_left_behind_is_closed_as_interrupted() -> Result<(), DbError> {
    let mut ws = Workspace::in_memory()?;
    let pid = ws.projects(false)?[0].id.clone();
    let mut batches = one_run("suelta", &pid, T0_MS);
    batches.pop();
    ws.write_history(&batches)?;
    assert_eq!(ws.runs(&pid, &RunFilter::default())?[0].ended_ms, None);
    assert_eq!(ws.close_interrupted(&pid)?, 1);
    let r = &ws.runs(&pid, &RunFilter::default())?[0];
    assert!(r.interrupted);
    assert_eq!((r.ended_ms, r.sim_s), (Some(T0_MS + 9_000), 9.0));
    assert_eq!(ws.close_interrupted(&pid)?, 0);
    let before = RunFilter {
        until_ms: Some(T0_MS),
        ..Default::default()
    };
    assert!(ws.runs(&pid, &before)?.is_empty());
    Ok(())
}

#[test]
fn experiment_runs_are_linked_when_the_project_is_saved() -> Result<(), DbError> {
    let mut ws = Workspace::in_memory()?;
    let pid = ws.projects(false)?[0].id.clone();
    let mut p = ws.load(&pid)?;
    let e = Experiment::new(ElementId::new("exp-001"), "Base");
    let run = ExperimentRun::new(
        ElementId::new("cor-001"),
        e.clone(),
        jiff::Timestamp::UNIX_EPOCH,
        "prueba",
        vec![(0, vec![]), (1, vec![])],
        false,
    );
    p.experiments.list.push(e);
    p.experiments.record(run);
    ws.save(&pid, &p)?;
    ws.save(&pid, &p)?;
    assert_eq!(
        ws.experiment_runs(&pid)?.len(),
        1,
        "guardar dos veces no duplica"
    );
    let only = RunFilter {
        kind: Some(RunKind::Experiment),
        ..Default::default()
    };
    let reps = ws.runs(&pid, &only)?;
    assert_eq!(reps.len(), 2, "una fila por réplica");
    assert_eq!(reps[0].info.scenario, "Base");
    Ok(())
}

#[test]
fn an_hour_at_one_second_with_fifty_tags_writes_fast_and_a_day_reads_fast() -> Result<(), DbError> {
    let path = std::env::temp_dir().join(format!("brew-historial-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let ws = Workspace::open(&path)?;
    let pid = ws.projects(false)?[0].id.clone();
    let historian = Historian::spawn(&path)?;
    let started = std::time::Instant::now();
    historian.send(Batch::Begin(info("rendimiento", &pid, T0_MS)));
    let mut reduce = Reducer::new(60.0);
    let mut minutes = Aggregator::new(MINUTE_S);
    let (mut kept, mut raw) = (0, 0);
    for step in 0..3600 {
        let t = f64::from(step);
        let mut rows = Vec::new();
        let mut aggs = Vec::new();
        for k in 0..50 {
            let tag = format!("TT-{k:03}");
            // Señal lenta con un poco de ruido determinista.
            let v =
                20.0 + (t / 300.0 + f64::from(k)).sin() * 5.0 + ((step * 7 + k) % 11) as f64 * 0.01;
            raw += 1;
            if reduce.keep(&tag, t, v, 0.1, "OK") {
                rows.push(sample(&tag, t, T0_MS, v));
            }
            if let Some((tag, b)) = minutes.push(&tag, t, v) {
                aggs.push(Aggregate {
                    tag,
                    t_s: b.start_s,
                    ts_ms: T0_MS + (b.start_s * 1000.0) as i64,
                    min: b.min,
                    max: b.max,
                    avg: b.mean(),
                    last: b.last,
                    n: b.n,
                });
            }
        }
        kept += rows.len();
        historian.send(Batch::Samples {
            run_id: "rendimiento".into(),
            project_id: pid.clone(),
            rows,
        });
        if !aggs.is_empty() {
            historian.send(Batch::Aggregates {
                run_id: "rendimiento".into(),
                project_id: pid.clone(),
                hour: false,
                rows: aggs,
            });
        }
    }
    historian.flush();
    let wrote = started.elapsed();
    assert_eq!(historian.take_error(), None);
    let size = ws.size_bytes()?;
    let read = std::time::Instant::now();
    let day = ws.tag_trend(&pid, "TT-007", T0_MS, T0_MS + DAY_MS)?;
    let took = read.elapsed();
    println!(
        "{raw} lecturas, {kept} guardadas tras la banda; escritura {wrote:?}; base {} KiB; \
         tendencia de un día ({} puntos, {}) en {took:?}",
        size / 1024,
        day.points.len(),
        day.level
    );
    drop(historian);
    drop(ws);
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
    assert!(kept < raw, "la banda muerta reduce");
    assert_eq!(day.points.len(), 59, "minutos cerrados de una hora");
    assert!(
        took.as_millis() < 200,
        "la tendencia de un día tardó {took:?}"
    );
    assert!(wrote.as_secs() < 60, "la escritura tardó {wrote:?}");
    Ok(())
}
