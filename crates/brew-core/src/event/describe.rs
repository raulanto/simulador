//! Texto de cada evento para la bitácora, en español.

use super::EventKind;
use crate::connection::PortRef;
use crate::id::ElementId;

impl EventKind {
    pub fn describe(&self, source: &ElementId) -> String {
        let end = |p: &PortRef| format!("{}.{}", p.element_id, p.port_id);
        match self {
            Self::ProjectLoaded { name } => format!("Proyecto «{name}» cargado"),
            Self::EquipmentStateChanged { from, to } => {
                format!("{source}: {} → {}", from.label(), to.label())
            }
            Self::CommandRejected { reason } => format!("Comando rechazado: {reason}"),
            Self::EquipmentAdded { tag } => format!("{tag} agregado al plano"),
            Self::EquipmentRemoved { tag } => format!("{tag} quitado del plano"),
            Self::EquipmentMoved { to, .. } => {
                format!("{source} movido a ({:.0}, {:.0}) mm", to.x, to.y)
            }
            Self::EquipmentResized { to, .. } => {
                format!("{source} ahora mide {:.0} × {:.0} mm", to.width, to.height)
            }
            Self::Connected { from, to } => format!("Conexión {} → {}", end(from), end(to)),
            Self::Disconnected { from, to } => {
                format!("Desconexión {} → {}", end(from), end(to))
            }
            Self::SequenceSaved { name } => format!("Secuencia «{name}» guardada"),
            Self::EquipmentFramed {
                position: p,
                size: s,
            } => format!(
                "{source} en ({:.1}, {:.1}) mm, {:.1} × {:.1} mm",
                p.x, p.y, s.width, s.height
            ),
            Self::StyleChanged => format!("{source}: aspecto cambiado"),
            Self::SensorChanged { tag } => format!("{tag}: parámetros del sensor cambiados"),
            Self::PowerChanged { from, to } => {
                let w =
                    |p: &Option<f64>| p.map_or("sin potencia".to_string(), |w| format!("{w:.0} W"));
                format!("{source}: potencia {} → {}", w(from), w(to))
            }
            Self::SequenceRemoved { name } => format!("Secuencia «{name}» borrada"),
            Self::ProjectInfoChanged { name } => {
                format!("Configuración del proyecto «{name}» guardada")
            }
            Self::ComponentTypeSaved { name } => format!("Tipo de catálogo «{name}» guardado"),
            Self::ComponentTypeRemoved { name } => format!("Tipo de catálogo «{name}» borrado"),
            Self::InstrumentTypeSaved { name } => format!("Tipo de instrumento «{name}» guardado"),
            Self::InstrumentTypeRemoved { name } => format!("Tipo de instrumento «{name}» borrado"),
            Self::SensorMounted { tag, on } => format!("Sensor {tag} montado en {on}"),
            Self::SensorUnmounted { tag } => format!("Sensor {tag} quitado"),
            Self::Renamed { from, to } => format!("{from} ahora se llama {to}"),
            Self::ConstraintsChanged => format!("{source}: restricciones cambiadas"),
            Self::PortsChanged => format!("{source}: DN de los puertos cambiado"),
            Self::Anchored { host: Some(h) } => format!("{source}: anclado a {h}"),
            Self::Anchored { host: None } => format!("{source}: suelto, sin anfitrión"),
            Self::PipeStyleChanged => format!("Tubería {source}: aspecto cambiado"),
            Self::Restacked => "Orden de las capas cambiado".into(),
            Self::Grouped { label, count } => format!("{label} ({count} cambios)"),
            Self::Undone(inner) => format!("Deshecho: {}", inner.describe(source)),
            Self::Redone(inner) => format!("Rehecho: {}", inner.describe(source)),
            Self::AlertRaised {
                alert_id,
                severity,
                value,
                threshold,
                source: limit,
            } if limit.starts_with("NE") => format!(
                "Alerta {alert_id} ({}) en {source}: diagnóstico {limit}, lectura {value:.1}",
                severity.label()
            ),
            Self::AlertRaised {
                alert_id,
                severity,
                value,
                threshold,
                source: limit,
            } => format!(
                "Alerta {alert_id} ({}) en {source}: {limit} {value:.1} cruzó {threshold}",
                severity.label()
            ),
            Self::AlertAcknowledged { alert_id } => format!("Alerta {alert_id} reconocida"),
            Self::AlertResolved { alert_id } => format!("Alerta {alert_id} resuelta"),
            Self::AlertReturned { alert_id } => {
                format!("Alerta {alert_id}: volvió a lo normal sin reconocer")
            }
            Self::InterlockTripped { reason } => format!("{source} bloqueado: {reason}"),
            Self::InterlockCleared => format!("{source}: interbloqueo despejado"),
            Self::EmergencyStop => "PARO DE EMERGENCIA: todos los equipos apagados".into(),
            Self::EmergencyReset => "Paro de emergencia restablecido".into(),
            Self::FaultInjected => format!("{source}: falla simulada"),
            Self::FaultReset => format!("{source}: falla restablecida"),
            Self::SensorFaultSet { fault: Some(f) } => {
                format!("{source}: falla de instrumento simulada ({})", f.label())
            }
            Self::SensorFaultSet { fault: None } => {
                format!("{source}: falla de instrumento quitada")
            }
            Self::ModeChanged { mode } => format!("Modo {}", mode.label()),
            Self::SimulationReset => "Simulación reiniciada: todo apagado, primera etapa".into(),
            Self::DrawingChanged { label }
            | Self::ElectricalChanged { label }
            | Self::ExperimentsChanged { label }
            | Self::FormulasChanged { label }
            | Self::ModulesChanged { label } => label.clone(),
            Self::CostsChanged => "Configuración de costos guardada".into(),
            Self::CircuitTripped { reason, loads } => format!(
                "{source}: disparó la protección ({reason}); sin tensión: {}",
                if loads.is_empty() {
                    "ninguna carga".to_string()
                } else {
                    loads.join(", ")
                }
            ),
            Self::CircuitReset => format!("{source}: protección rearmada"),
            Self::WarehouseSaved { code } => format!("Almacén {code} guardado"),
            Self::WarehouseRemoved { code } => format!("Almacén {code} quitado"),
            Self::MaterialClassSaved { code } => format!("Clase de material {code} guardada"),
            Self::MaterialClassRemoved { code } => format!("Clase de material {code} quitada"),
            Self::MaterialClassAssigned { class } => match class {
                Some(c) => format!("{source}: ahora es de la clase {c}"),
                None => format!("{source}: sin clase"),
            },
            Self::StagesChanged { codes } => {
                format!("Etapas del proyecto: {}", codes.join(" → "))
            }
            Self::StageChanged {
                from,
                to,
                forced,
                text,
            } => format!(
                "Etapa {}{}",
                if text.is_empty() {
                    format!("{from} → {to}")
                } else {
                    text.clone()
                },
                if *forced { " (forzada)" } else { "" }
            ),
            Self::SequenceStarted { name } => format!("Secuencia «{name}» iniciada"),
            Self::StepStarted { index, label } => format!("Paso {}: {label}", index + 1),
            Self::StepSkipped { index, reason } => {
                format!("Paso {} saltado: {reason}", index + 1)
            }
            Self::StepBranched { index, reason } => {
                format!("Paso {} por la rama «No»: {reason}", index + 1)
            }
            Self::NodeNote { index, text } => format!("Nodo {}: {text}", index + 1),
            Self::StepRetried {
                index,
                attempt,
                reason,
            } => {
                format!("Paso {}: reintento {attempt}: {reason}", index + 1)
            }
            Self::SequenceWaiting { reason } => format!("Secuencia en espera: {reason}"),
            Self::SequencePaused => "Secuencia en pausa".into(),
            Self::SequenceResumed => "Secuencia reanudada".into(),
            Self::SequenceFinished => "Secuencia terminada".into(),
            Self::SequenceFailed { reason } => format!("Secuencia detenida: {reason}"),
            Self::SequenceAborted { reason } => format!("Secuencia abortada: {reason}"),
            Self::Material(m) => m.describe(source),
            Self::Batch(b) => b.describe(source),
            Self::Access(a) => a.describe(source),
            Self::Safety(s) => s.describe(source),
            Self::Piping(p) => p.describe(source),
            Self::Manufacturing(m) => m.describe(source),
            Self::Packaging(p) => p.describe(source),
            Self::Supply(p) => p.describe(source),
            Self::Transport(p) => p.describe(source),
        }
    }
}
