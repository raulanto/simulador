//! Logística y transporte (ADR 0015, fase H): una red de nodos y segmentos sobre el plano,
//! vehículos (montacargas y AGV) con velocidad cargado y vacío, batería y costos, bandas
//! transportadoras y qué movimientos de material toman tiempo de viaje. Sin red, todo sigue
//! siendo instantáneo como antes.

mod check;
mod path;
mod run;

pub use check::{problems, trip_issues};
pub use path::{Route, shortest};
pub use run::{Job, JobState, Lane, Payload, SegmentUse, TransportRun, VehicleRun, VehicleState};

use serde::{Deserialize, Serialize};

use crate::id::ElementId;

/// Un viaje pedido a mano (consola «rutas viaje» o la pestaña).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransportCommand {
    Trip {
        from: ElementId,
        to: ElementId,
        what: String,
    },
}

/// Un punto de la red: muelle, almacén, estación o cruce.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: ElementId,
    pub name: String,
    /// Posición en el plano, en mm.
    pub x_mm: f64,
    pub y_mm: f64,
}

/// Un tramo entre dos nodos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    pub id: ElementId,
    pub from: ElementId,
    pub to: ElementId,
    /// Solo se recorre de `from` a `to`.
    #[serde(default)]
    pub one_way: bool,
    /// Un carril: un solo vehículo a la vez, en cualquier sentido.
    #[serde(default)]
    pub single_lane: bool,
    /// Largo a mano, en m; sin él, la distancia recta entre los nodos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_m: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VehicleKind {
    Forklift,
    Agv,
}

impl VehicleKind {
    pub const ALL: [Self; 2] = [Self::Forklift, Self::Agv];

    pub fn label(self) -> &'static str {
        match self {
            Self::Forklift => "Montacargas",
            Self::Agv => "AGV",
        }
    }
}

/// Batería de un AGV: autonomía andando, tiempo de carga completa y cuándo ir a cargar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Battery {
    /// Minutos de marcha con la batería llena.
    pub autonomy_min: f64,
    /// Minutos para cargar de 0 a 100 %.
    pub charge_min: f64,
    /// Va a cargar al terminar un viaje si queda menos de esto, en %.
    pub low_pct: f64,
    /// Nodo del cargador.
    pub charger: ElementId,
}

/// Un vehículo de la flota.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vehicle {
    pub id: ElementId,
    pub name: String,
    pub kind: VehicleKind,
    /// Dónde empieza y adónde vuelve a cargar si no tiene cargador.
    pub home: ElementId,
    /// m/s.
    pub speed_loaded: f64,
    pub speed_empty: f64,
    /// Cuánto lleva por viaje, en la unidad del material (0 = sin límite).
    #[serde(default)]
    pub capacity: f64,
    /// s de carga y de descarga.
    #[serde(default)]
    pub load_s: f64,
    #[serde(default)]
    pub unload_s: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battery: Option<Battery>,
    /// Equipo del plano que lo representa: sus fallas, mantenimiento y turnos (ADR 0012) lo
    /// dejan sin servicio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equipment_id: Option<ElementId>,
    /// Costo por hora en servicio y por km recorrido (ADR 0011).
    #[serde(default)]
    pub cost_per_h: f64,
    #[serde(default)]
    pub cost_per_km: f64,
}

/// Banda transportadora entre dos nodos: no necesita vehículo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Conveyor {
    pub id: ElementId,
    pub name: String,
    pub from: ElementId,
    pub to: ElementId,
    pub length_m: f64,
    /// m/s.
    pub speed: f64,
    /// Largo que ocupa cada carga, en m: la banda lleva a lo más largo / celda.
    pub cell_m: f64,
    /// Acumula: lo que no cabe espera a la entrada sin detener la banda.
    #[serde(default = "yes")]
    pub accumulating: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equipment_id: Option<ElementId>,
}

fn yes() -> bool {
    true
}

/// Qué movimientos de material toman tiempo de viaje.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MoveKind {
    /// Lo que llega de una orden de compra, del muelle al almacén.
    Receipt,
    /// Producto terminado de la línea de envasado al almacén o al embarque.
    FinishedGoods,
}

impl MoveKind {
    pub const ALL: [Self; 2] = [Self::Receipt, Self::FinishedGoods];

    pub fn label(self) -> &'static str {
        match self {
            Self::Receipt => "Recepción de compras",
            Self::FinishedGoods => "Producto terminado",
        }
    }
}

/// Un movimiento que viaja: de dónde a dónde y en qué.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MoveRule {
    pub kind: MoveKind,
    pub from: ElementId,
    pub to: ElementId,
    /// Banda que lo lleva; sin ella, el vehículo libre más cercano (del tipo, si se da).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conveyor: Option<ElementId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vehicle_kind: Option<VehicleKind>,
    /// Ubicación del almacén donde queda el producto terminado.
    #[serde(default)]
    pub location: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Transport {
    pub nodes: Vec<Node>,
    pub segments: Vec<Segment>,
    pub vehicles: Vec<Vehicle>,
    pub conveyors: Vec<Conveyor>,
    pub moves: Vec<MoveRule>,
}

impl Transport {
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
            && self.segments.is_empty()
            && self.vehicles.is_empty()
            && self.conveyors.is_empty()
            && self.moves.is_empty()
    }

    pub fn node(&self, id: &ElementId) -> Option<&Node> {
        self.nodes.iter().find(|n| &n.id == id)
    }

    pub fn vehicle(&self, id: &ElementId) -> Option<&Vehicle> {
        self.vehicles.iter().find(|v| &v.id == id)
    }

    pub fn conveyor(&self, id: &ElementId) -> Option<&Conveyor> {
        self.conveyors.iter().find(|c| &c.id == id)
    }

    pub fn rule(&self, kind: MoveKind) -> Option<&MoveRule> {
        self.moves.iter().find(|m| m.kind == kind)
    }

    /// Largo de un segmento en m.
    pub fn length_m(&self, s: &Segment) -> f64 {
        s.length_m
            .unwrap_or_else(|| match (self.node(&s.from), self.node(&s.to)) {
                (Some(a), Some(b)) => (a.x_mm - b.x_mm).hypot(a.y_mm - b.y_mm) / 1000.0,
                _ => 0.0,
            })
    }
}

#[cfg(test)]
pub(crate) mod tests;
