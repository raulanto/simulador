//! Eventos de usuarios, roles y autorizaciones.

use serde::{Deserialize, Serialize};

use crate::auth::Permission;
use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AccessEvent {
    /// Un equipo que la requiere quedó esperando autorización.
    AuthorizationRequested {
        request: ElementId,
        by: String,
    },
    AuthorizationResolved {
        request: ElementId,
        approved: bool,
    },
    UserAdded {
        name: String,
        role: String,
    },
    UserRoleChanged {
        name: String,
        role: String,
    },
    PermissionChanged {
        role: String,
        permission: Permission,
        allowed: bool,
    },
}

impl AccessEvent {
    pub fn describe(&self, source: &ElementId) -> String {
        match self {
            Self::AuthorizationRequested { request, by } => {
                format!("{source}: {by} pidió encenderlo; espera autorización ({request})")
            }
            Self::AuthorizationResolved {
                request,
                approved: true,
            } => format!("{source}: autorizado ({request})"),
            Self::AuthorizationResolved {
                request,
                approved: false,
            } => format!("{source}: autorización rechazada ({request})"),
            Self::UserAdded { name, role } => format!("Usuario {name} agregado como {role}"),
            Self::UserRoleChanged { name, role } => format!("{name} ahora es {role}"),
            Self::PermissionChanged {
                role,
                permission,
                allowed,
            } => format!(
                "{role}: {} «{}»",
                if *allowed { "puede" } else { "ya no puede" },
                permission.label()
            ),
        }
    }
}
