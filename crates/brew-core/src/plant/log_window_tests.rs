//! Bitácora con ventana (esquema 26): una alarma que se prende y apaga miles de veces deja la
//! memoria acotada, lo olvidado está completo en «la base» y el resultado no cambia.

use super::Plant;
use super::run_tests::{plant_with, tick};
use crate::event::{Event, EventKind};

/// Prende la alarma alta (80 °C con 3 s de retardo) y la apaga, `cycles` veces. Si `spill`,
/// cada 50 pasos pasa todo a `base` y deja 200 en memoria, como la app cada 2 s.
fn flap(cycles: usize, spill: bool) -> (Plant, Vec<Event>) {
    let mut p = plant_with(vec![], vec![]);
    let mut base: Vec<Event> = Vec::new();
    let mut n = 0;
    for _ in 0..cycles {
        for t in [85.0, 85.0, 85.0, 85.0, 85.0, 20.0, 20.0] {
            tick(&mut p, t);
            n += 1;
            if spill && n % 50 == 0 {
                let saved = base.last().map_or(0, |e| e.seq + 1);
                base.extend_from_slice(p.log().since(saved));
                let next = p.log().next_seq();
                p.trim_log(next, 200);
            }
        }
    }
    (p, base)
}

#[test]
fn a_flapping_alarm_keeps_memory_bounded_and_nothing_is_lost() {
    let (full, _) = flap(3000, false);
    let (window, base) = flap(3000, true);
    let raised = |events: &[Event]| {
        events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::AlertRaised { .. }))
            .count()
    };
    assert!(raised(full.log().all()) >= 3000);
    // Memoria acotada: la ventana más lo de un tramo de 50 pasos.
    assert!(window.log().all().len() <= 200 + 50 * 4);
    // Lo olvidado está en la base y, junto con la memoria, es la bitácora completa.
    let first = window.log().first_seq();
    let mut joined: Vec<Event> = base.into_iter().filter(|e| e.seq < first).collect();
    joined.extend_from_slice(window.log().all());
    assert_eq!(joined, full.log().all());
    // Lo demás no cambia: mismas alertas, mismo estado y mismo número del próximo evento.
    assert_eq!(window.alerts().all(), full.alerts().all());
    assert_eq!(window.log().next_seq(), full.log().next_seq());
    assert_eq!(window.project, full.project);
}
