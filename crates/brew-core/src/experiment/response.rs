//! Variables de respuesta: lo que se mide en cada réplica.

use serde::{Deserialize, Serialize};

use crate::id::ElementId;
use crate::project::Project;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ResponseKind {
    /// Promedio de un sensor después del calentamiento (por paso de simulación).
    SensorMean {
        sensor_id: ElementId,
    },
    SensorMin {
        sensor_id: ElementId,
    },
    SensorMax {
        sensor_id: ElementId,
    },
    /// Última lectura al terminar.
    SensorFinal {
        sensor_id: ElementId,
    },
    /// Potencia de los equipos encendidos por el tiempo, después del calentamiento, kWh.
    EnergyKwh,
    /// Número de la etapa al terminar (1 = la primera del proyecto).
    StageReached,
    /// 1 si la secuencia terminó bien, 0 si no.
    SequenceFinished,
    /// Tiempo en marcha de la secuencia, s.
    SequenceTime,
    /// Entidades que entraron a un paso de la secuencia (contador del nodo).
    NodeEntered {
        step: usize,
    },
    /// Segundos con recurso ocupado en un paso.
    NodeBusy {
        step: usize,
    },
    /// Existencias de un material al terminar, en su unidad.
    Stock {
        material_id: ElementId,
    },
    /// Una fila del reporte de estadísticas (`stats::Row::key`), con su etiqueta.
    Statistic {
        key: String,
        label: String,
    },
    /// Fórmula evaluada al terminar la réplica (ADR 0010), con su etiqueta.
    Formula {
        expr: String,
        label: String,
    },
}

impl ResponseKind {
    /// Las que no dependen de nada elegido, para el menú de agregar.
    pub const PLAIN: [ResponseKind; 4] = [
        ResponseKind::EnergyKwh,
        ResponseKind::StageReached,
        ResponseKind::SequenceFinished,
        ResponseKind::SequenceTime,
    ];

    pub fn label(&self, p: &Project) -> String {
        let tag = |id: &ElementId| p.sensor(id).map_or(id.0.clone(), |s| s.tag.clone());
        let unit = |id: &ElementId| p.sensor(id).map_or("", |s| s.unit.symbol());
        match self {
            Self::SensorMean { sensor_id } => {
                format!("{} promedio ({})", tag(sensor_id), unit(sensor_id))
            }
            Self::SensorMin { sensor_id } => {
                format!("{} mínimo ({})", tag(sensor_id), unit(sensor_id))
            }
            Self::SensorMax { sensor_id } => {
                format!("{} máximo ({})", tag(sensor_id), unit(sensor_id))
            }
            Self::SensorFinal { sensor_id } => {
                format!("{} al final ({})", tag(sensor_id), unit(sensor_id))
            }
            Self::EnergyKwh => "Energía (kWh)".into(),
            Self::StageReached => "Etapa alcanzada (n.º)".into(),
            Self::SequenceFinished => "Secuencia terminada (1/0)".into(),
            Self::SequenceTime => "Tiempo de la secuencia (s)".into(),
            Self::NodeEntered { step } => format!("Entradas al paso {}", step + 1),
            Self::NodeBusy { step } => format!("Ocupado en el paso {} (s)", step + 1),
            Self::Statistic { label, .. } => label.clone(),
            Self::Formula { label, expr } if label.trim().is_empty() => expr.clone(),
            Self::Formula { label, .. } => label.clone(),
            Self::Stock { material_id } => format!(
                "Existencias de {}",
                p.inventory
                    .material(material_id)
                    .map_or(material_id.0.clone(), |m| m.name.clone())
            ),
        }
    }

    pub fn formula(&self) -> Option<&str> {
        match self {
            Self::Formula { expr, .. } => Some(expr),
            _ => None,
        }
    }

    pub fn sensor(&self) -> Option<&ElementId> {
        match self {
            Self::SensorMean { sensor_id }
            | Self::SensorMin { sensor_id }
            | Self::SensorMax { sensor_id }
            | Self::SensorFinal { sensor_id } => Some(sensor_id),
            _ => None,
        }
    }
}
