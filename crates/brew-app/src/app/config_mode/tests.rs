use super::*;

fn herms() -> Project {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../projects/plantilla-herms.brew.json"
    );
    brew_store::load(path).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn abre_configurar_si_falta_lo_minimo_y_luego_recuerda() {
    let mut ui = ConfigUi::default();
    let empty = Facts::default();
    assert_eq!(ui.current(Sheet::Costs, &empty), Sub::Configure);
    assert_eq!(ui.current(Sheet::Experiments, &empty), Sub::Configure);
    let ready = Facts {
        costs: true,
        experiments: 1,
        ..Facts::default()
    };
    assert_eq!(ui.current(Sheet::Costs, &ready), Sub::Results);
    // Lo elegido gana, en los dos sentidos.
    ui.choose(Sheet::Costs, Sub::Configure);
    assert_eq!(ui.current(Sheet::Costs, &ready), Sub::Configure);
    ui.choose(Sheet::Costs, Sub::Results);
    assert_eq!(ui.current(Sheet::Costs, &empty), Sub::Results);
    // Sin red de rutas se dibuja en el plano: la pestaña abre en resultados con su aviso.
    assert_eq!(ui.current(Sheet::Transport, &empty), Sub::Results);
    let routes = Facts {
        routes: true,
        ..Facts::default()
    };
    assert_eq!(ui.current(Sheet::Transport, &routes), Sub::Configure);
    assert!(!ui.is_advanced(Sheet::Costs));
    ui.set_advanced(Sheet::Costs, true);
    assert!(ui.is_advanced(Sheet::Costs) && !ui.is_advanced(Sheet::Supply));
}

fn every_section_in_advanced<T: Part + std::fmt::Debug>(count_before: usize) {
    assert_eq!(T::ALL.len(), count_before, "no se quitó ninguna sección");
    assert_eq!(shown::<T>(true, None), T::ALL.to_vec());
    let simple = shown::<T>(false, None);
    assert!(!simple.is_empty() && simple.len() < T::ALL.len());
    assert!(simple.iter().all(|s| !s.advanced()));
}

#[test]
fn avanzado_muestra_todas_las_secciones_de_antes() {
    every_section_in_advanced::<CostPart>(8);
    every_section_in_advanced::<MaintenancePart>(5);
    every_section_in_advanced::<SupplyPart>(4);
    every_section_in_advanced::<TransportPart>(5);
}

#[test]
fn la_seccion_que_falta_va_primero() {
    let v = shown(false, Some(TransportPart::Vehicles));
    assert_eq!(v[0], TransportPart::Vehicles);
    assert_eq!(v.len(), shown::<TransportPart>(false, None).len());
    // Una avanzada pedida en modo simple no aparece de más.
    assert_eq!(
        shown(false, Some(CostPart::Others)),
        shown::<CostPart>(false, None)
    );
}

#[test]
fn cuenta_los_ajustes_avanzados_activos() {
    let mut p = Project::new("x");
    assert!(active_advanced::<CostPart>(&p).is_empty());
    assert!(active_advanced::<SupplyPart>(&p).is_empty());
    p.supply.holding_pct_year = 30.0;
    p.manufacturing.technicians = 2;
    assert_eq!(active_advanced::<SupplyPart>(&p), [SupplyPart::General]);
    assert_eq!(
        active_advanced::<MaintenancePart>(&p),
        [MaintenancePart::General]
    );
    // HERMS trae ejemplos en casi todo: el modo simple debe nombrarlos.
    let h = herms();
    assert!(!active_advanced::<CostPart>(&h).is_empty());
    assert!(!active_advanced::<TransportPart>(&h).is_empty());
}
