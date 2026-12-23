//! Roles, usuarios y permisos. Cada `Command` pide un permiso (`required`) y `Plant` lo valida
//! contra el rol del usuario que lo envía. La interfaz solo oculta o deshabilita botones.

mod command;
mod required;

pub use command::AuthCommand;
pub use required::required;

use serde::{Deserialize, Serialize};

use crate::event::UserId;
use crate::id::ElementId;

/// Permisos finos que se asignan a los roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Permission {
    /// Encender y apagar equipos, operar secuencias y simular fallas.
    OperateEquipment,
    /// Autorizar el arranque de un equipo que lo requiere.
    AuthorizeCritical,
    ForceStage,
    EditPlan,
    /// Interbloqueos, etapas, secuencias, recetas y modo.
    EditRules,
    ReceiveMaterial,
    InspectMaterial,
    /// Ajustes, mermas y devoluciones.
    AdjustInventory,
    /// Crear, cancelar y cerrar lotes de producción.
    ManageBatches,
    AcknowledgeAlerts,
    ManageUsers,
    /// Rearmar después de un paro de emergencia.
    ResetEmergency,
    /// Crear, cambiar y borrar alarmas ISA-18.2 y suprimirlas o sacarlas de servicio.
    EditAlarms,
    /// Puentear un interbloqueo por un tiempo, con motivo.
    BypassInterlocks,
    /// Cambiar la moneda y las tarifas de los costos (ADR 0011).
    EditCosts,
    /// Editar fallas, planes de mantenimiento y turnos, y lanzar órdenes (ADR 0012).
    Maintenance,
    /// Encender y apagar módulos del proyecto (ADR 0016).
    ManageModules,
}

impl Permission {
    pub const ALL: [Permission; 17] = [
        Self::OperateEquipment,
        Self::AuthorizeCritical,
        Self::ForceStage,
        Self::EditPlan,
        Self::EditRules,
        Self::ReceiveMaterial,
        Self::InspectMaterial,
        Self::AdjustInventory,
        Self::ManageBatches,
        Self::AcknowledgeAlerts,
        Self::ManageUsers,
        Self::ResetEmergency,
        Self::EditAlarms,
        Self::BypassInterlocks,
        Self::EditCosts,
        Self::Maintenance,
        Self::ManageModules,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OperateEquipment => "Encender equipos",
            Self::AuthorizeCritical => "Autorizar equipos críticos",
            Self::ForceStage => "Forzar etapa",
            Self::EditPlan => "Editar el plano",
            Self::EditRules => "Editar reglas y secuencias",
            Self::ReceiveMaterial => "Recibir material",
            Self::InspectMaterial => "Inspeccionar material",
            Self::AdjustInventory => "Ajustar inventario",
            Self::ManageBatches => "Gestionar lotes",
            Self::AcknowledgeAlerts => "Reconocer alertas",
            Self::ManageUsers => "Gestionar usuarios",
            Self::ResetEmergency => "Rearmar el paro",
            Self::EditAlarms => "Editar alarmas",
            Self::BypassInterlocks => "Puentear interbloqueos",
            Self::EditCosts => "Ver y editar costos",
            Self::Maintenance => "Mantenimiento y turnos",
            Self::ManageModules => "Administrar módulos",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Role {
    pub id: ElementId,
    pub name: String,
    pub permissions: Vec<Permission>,
}

impl Role {
    pub fn allows(&self, p: Permission) -> bool {
        self.permissions.contains(&p)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub id: UserId,
    pub name: String,
    pub role: ElementId,
}

/// Roles base: Operador, Supervisor y Administrador.
pub fn default_roles() -> Vec<Role> {
    use Permission::*;
    let operator = vec![OperateEquipment, AcknowledgeAlerts, ReceiveMaterial];
    let mut supervisor = operator.clone();
    supervisor.extend([
        AuthorizeCritical,
        ForceStage,
        EditRules,
        InspectMaterial,
        AdjustInventory,
        ManageBatches,
        ResetEmergency,
        EditAlarms,
        BypassInterlocks,
        EditCosts,
        Maintenance,
    ]);
    let role = |id: &str, name: &str, permissions| Role {
        id: ElementId::new(id),
        name: name.into(),
        permissions,
    };
    vec![
        role("operador", "Operador", operator),
        role("supervisor", "Supervisor", supervisor),
        role("administrador", "Administrador", Permission::ALL.to_vec()),
    ]
}

/// Un usuario por rol base.
pub fn default_users() -> Vec<User> {
    let user = |id: &str, name: &str, role: &str| User {
        id: UserId(id.into()),
        name: name.into(),
        role: ElementId::new(role),
    };
    vec![
        user("operador", "Operador", "operador"),
        user("supervisor", "Supervisor", "supervisor"),
        user("admin", "Administrador", "administrador"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_roles_grow_from_operator_to_admin() {
        let roles = default_roles();
        let count: Vec<usize> = roles.iter().map(|r| r.permissions.len()).collect();
        assert!(count[0] < count[1] && count[1] < count[2]);
        assert!(!roles[0].allows(Permission::AuthorizeCritical));
        assert!(roles[1].allows(Permission::AuthorizeCritical));
        assert!(!roles[1].allows(Permission::ManageUsers));
        assert!(roles[2].allows(Permission::ManageUsers));
    }
}
