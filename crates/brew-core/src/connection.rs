//! Puertos de los equipos y las conexiones entre ellos (tuberías y señales).

use serde::{Deserialize, Serialize};

use crate::id::ElementId;
use crate::style::PipeStyle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortKind {
    /// Tubería: mosto, agua, glicol, CO₂.
    Fluid,
    /// Señal de control o de medición.
    Signal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortDirection {
    In,
    Out,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Port {
    pub id: String,
    pub kind: PortKind,
    pub direction: PortDirection,
    /// DN de la boquilla (ISO 6708); `None` toma el de la línea que llega.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dn: Option<u16>,
}

impl Port {
    /// Una conexión va de una salida a una entrada del mismo tipo.
    pub fn can_feed(&self, to: &Port) -> bool {
        self.kind == to.kind
            && self.direction == PortDirection::Out
            && to.direction == PortDirection::In
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortRef {
    pub element_id: ElementId,
    pub port_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Connection {
    pub id: ElementId,
    pub from: PortRef,
    pub to: PortRef,
    #[serde(default)]
    pub style: PipeStyle,
    /// Especificación de la línea (esquema 12); `None` en señales.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec: Option<crate::piping::PipeSpec>,
    /// Problema introducido en modo prueba.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fault: Option<crate::piping::ScheduledFault>,
}
