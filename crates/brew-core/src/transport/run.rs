//! Lo que pasa con la flota en la corrida: viajes pedidos, vehículos con su ruta y sus
//! contadores, carriles ocupados y cargas sobre las bandas.

use std::collections::BTreeMap;

use super::Route;
use crate::id::ElementId;

/// Qué hacer al entregar.
#[derive(Debug, Clone, PartialEq)]
pub enum Payload {
    /// Solo el viaje.
    Nothing,
    /// Recibir la orden de compra (por su índice en `SupplyRun::orders`).
    Receipt { order: usize },
    /// Pasar el lote a otra ubicación.
    Transfer { lot_id: ElementId, location: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobState {
    Waiting,
    /// Lo lleva el vehículo con ese índice.
    Assigned(usize),
    OnConveyor,
    Delivered,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub id: u64,
    pub from: ElementId,
    pub to: ElementId,
    pub what: String,
    pub conveyor: Option<ElementId>,
    pub vehicle_kind: Option<super::VehicleKind>,
    pub created_s: f64,
    pub picked_s: Option<f64>,
    pub state: JobState,
    pub payload: Payload,
    /// Cuánto lleva, en la unidad del material (0 = no cuenta para la capacidad del vehículo).
    pub qty: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VehicleState {
    #[default]
    Idle,
    /// Vacío, hacia donde recoge.
    ToPickup,
    Loading,
    /// Cargado, hacia donde entrega.
    Delivering,
    Unloading,
    ToCharger,
    Charging,
}

impl VehicleState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "Libre",
            Self::ToPickup => "Va por la carga",
            Self::Loading => "Cargando",
            Self::Delivering => "Lleva la carga",
            Self::Unloading => "Descargando",
            Self::ToCharger => "Va a cargar",
            Self::Charging => "Cargando batería",
        }
    }
}

/// Un vehículo en la corrida.
impl VehicleRun {
    /// Lo que se muestra: fuera de servicio manda sobre lo que estaba haciendo.
    pub fn label(&self) -> &'static str {
        if self.down {
            "Fuera de servicio"
        } else {
            self.state.label()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct VehicleRun {
    /// Último nodo que tocó.
    pub at: ElementId,
    pub state: VehicleState,
    pub job: Option<u64>,
    /// Otras cargas del mismo origen y destino que van en el mismo viaje (*picking*).
    pub extra: Vec<u64>,
    pub route: Route,
    /// Segmento de la ruta en el que va y cuánto lleva de él, en m.
    pub leg: usize,
    pub progress_m: f64,
    /// s que faltan para cargar, descargar o cargar batería.
    pub timer_s: f64,
    pub battery_pct: f64,
    /// Esperando a que se libere un carril.
    pub blocked: bool,
    /// Su equipo está en falla, mantenimiento o fuera de turno (ADR 0012): no se mueve.
    pub down: bool,
    pub busy_s: f64,
    pub loaded_s: f64,
    pub empty_s: f64,
    pub trips: u32,
    pub empty_trips: u32,
    pub distance_m: f64,
    pub congestion_s: f64,
    pub charge_s: f64,
    pub down_s: f64,
}

/// Una banda en la corrida: cargas con su posición desde la entrada, en m.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ConveyorRun {
    pub items: Vec<(u64, f64)>,
    pub carried: u32,
    pub busy_s: f64,
    /// Integral de la ocupación (cargas × s), para el promedio.
    pub load_s: f64,
}

/// Un segmento de un carril: quién lo ocupa y desde cuándo está libre (s de simulación).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lane {
    pub holder: Option<usize>,
    pub free_at: f64,
}

/// Los carriles únicos por índice de segmento.
pub type SegmentUse = BTreeMap<usize, Lane>;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TransportRun {
    pub vehicles: Vec<VehicleRun>,
    pub jobs: Vec<Job>,
    pub next_job: u64,
    pub lanes: SegmentUse,
    pub conveyors: BTreeMap<ElementId, ConveyorRun>,
    /// Viajes entregados y la suma de lo que esperaron por vehículo (de pedido a recoger).
    pub delivered: u32,
    pub wait_sum_s: f64,
    pub since_s: f64,
    /// Cargas que entregaron los vehículos (cada viaje lleva una o más).
    pub loads: u32,
}

/// Entregados que se guardan para la vista; los demás solo cuentan.
const KEEP_DONE: usize = 100;

impl TransportRun {
    pub fn job(&self, id: u64) -> Option<&Job> {
        self.jobs.iter().find(|j| j.id == id)
    }

    pub fn waiting(&self) -> impl Iterator<Item = &Job> {
        self.jobs.iter().filter(|j| j.state != JobState::Delivered)
    }

    /// Quita entregados viejos para que la lista no crezca sin tope.
    pub(crate) fn prune(&mut self) {
        let done = self
            .jobs
            .iter()
            .filter(|j| j.state == JobState::Delivered)
            .count();
        if done > 2 * KEEP_DONE {
            let mut drop = done - KEEP_DONE;
            self.jobs.retain(|j| {
                let old = j.state == JobState::Delivered && drop > 0;
                if old {
                    drop -= 1;
                }
                !old
            });
        }
    }

    /// Borra lo medido (calentamiento de un experimento); viajes y vehículos siguen.
    pub fn reset(&mut self, now: f64) {
        for v in &mut self.vehicles {
            let keep = (
                v.at.clone(),
                v.state,
                v.job,
                v.extra.clone(),
                v.route.clone(),
                v.leg,
                v.progress_m,
            );
            let (timer, battery, blocked) = (v.timer_s, v.battery_pct, v.blocked);
            *v = VehicleRun::default();
            (v.at, v.state, v.job, v.extra, v.route, v.leg, v.progress_m) = keep;
            (v.timer_s, v.battery_pct, v.blocked) = (timer, battery, blocked);
        }
        for c in self.conveyors.values_mut() {
            (c.carried, c.busy_s, c.load_s) = (0, 0.0, 0.0);
        }
        (self.delivered, self.wait_sum_s, self.since_s, self.loads) = (0, 0.0, now, 0);
    }
}
