//! Muestras con marca UTC y secuencia, red simulada con latencia, jitter y pérdida, el receptor
//! que lo detecta, los formatos por un transporte, y la carga de miles de sensores.

use brew_core::sensor::Profile;
use brew_core::{ElementId, Project};
use brew_io::SimDriver;
use brew_io::wire::{self, FileSink, Loopback, Transport, modbus};

const TEMPLATE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../projects/plantilla-herms.brew.json"
);

fn project() -> Project {
    brew_store::load(TEMPLATE).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn samples_carry_utc_time_and_sequence() {
    let p = project();
    let mut d = SimDriver::new(&p, 3, 1.0);
    d.step();
    d.step();
    let tt = d
        .samples()
        .iter()
        .find(|s| s.tag == "TT-101")
        .cloned()
        .unwrap_or_else(|| panic!("TT-101 lee cada segundo"));
    assert_eq!(tt.at.to_string(), "2026-01-01T00:00:02Z");
    assert_eq!(tt.seq, 2);
    assert_eq!(tt.ucum, "Cel");
    let track = d.track(&tt.sensor_id).cloned().unwrap_or_default();
    assert_eq!((track.received, track.lost, track.out_of_order), (2, 0, 0));
}

#[test]
fn latency_jitter_and_loss_show_up_at_the_receiver() {
    let mut p = project();
    let id = ElementId::new("tt-101");
    let Some(s) = p.sensors.iter_mut().find(|s| s.id == id) else {
        panic!("sin TT-101")
    };
    s.sim.profile = Some(Profile::Ramp {
        from: 20.0,
        rate_per_s: 0.1,
    });
    s.sim.latency_ms = 2_000.0;
    s.sim.jitter_ms = 1_500.0;
    s.sim.loss = 0.1;
    let mut d = SimDriver::new(&p, 9, 1.0);
    for _ in 0..300 {
        d.step();
    }
    let t = d.track(&id).cloned().unwrap_or_default();
    assert!(t.lost > 5, "con 10 % de pérdida: {t:?}");
    assert!(
        t.out_of_order > 0,
        "jitter mayor que el periodo desordena: {t:?}"
    );
    assert!(t.received > 200);
    // La planta ve lo que llegó, con unos segundos de atraso sobre la rampa.
    let seen = t.last.as_ref().map_or(0.0, |s| s.value);
    assert!(seen < 50.0 && seen > 47.0, "{seen}");
    assert!(!t.stale(d.now_ms(), 1.0));
    assert!(
        t.stale(d.now_ms() + 10_000, 1.0),
        "sin muestras en 10 s queda vieja"
    );
}

#[test]
fn every_format_goes_through_any_transport() {
    let p = project();
    let mut d = SimDriver::new(&p, 1, 1.0);
    d.step();
    let mut loopback = Loopback::default();
    let mut file = FileSink { out: Vec::new() };
    file.send(wire::CSV_HEADER.as_bytes()).unwrap_or_default();
    for (i, s) in d.samples().iter().enumerate() {
        loopback.send(wire::json(s).as_bytes()).unwrap_or_default();
        file.send(wire::csv(s).as_bytes()).unwrap_or_default();
        let regs = modbus::registers(s);
        let frame = modbus::frame(i as u16, 1, i as u16 * modbus::REGISTERS, &regs);
        assert_eq!(frame.len(), 7 + 6 + 2 * regs.len());
        assert_eq!(modbus::value_of(&regs), Some(s.value as f32));
    }
    assert_eq!(loopback.sent.len(), d.samples().len());
    let text = String::from_utf8(file.out).unwrap_or_default();
    assert_eq!(text.lines().count(), d.samples().len() + 1);
    assert!(
        text.lines()
            .nth(1)
            .is_some_and(|l| l.starts_with("2026-01-01T00:00:01Z,"))
    );
}

/// Miles de sensores en un solo hilo, por lotes en cada paso (sin un hilo por sensor).
#[test]
fn five_thousand_sensors_step_in_time() {
    let mut p = project();
    let base = p.sensors[0].clone();
    for i in 0..5_000 {
        let mut s = base.clone();
        s.id = ElementId::new(format!("carga-{i}"));
        s.tag = format!("TT-9{i:04}");
        p.sensors.push(s);
    }
    let mut d = SimDriver::new(&p, 5, 1.0);
    let start = std::time::Instant::now();
    for _ in 0..10 {
        d.step();
    }
    let per_step = start.elapsed().as_secs_f64() * 100.0;
    println!("5 000 sensores: {per_step:.1} ms por paso");
    assert!(d.samples().len() > 5_000);
    // Holgado para compilación de depuración; en release es mucho menos.
    assert!(per_step < 250.0, "{per_step} ms por paso");
}
