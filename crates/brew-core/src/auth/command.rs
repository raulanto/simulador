//! Órdenes de usuarios, roles y autorizaciones.

use serde::{Deserialize, Serialize};

use super::Permission;
use crate::event::UserId;
use crate::id::ElementId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AuthCommand {
    /// Aprueba o rechaza el arranque pedido de un equipo que requiere autorización.
    Resolve {
        request_id: ElementId,
        approve: bool,
    },
    AddUser {
        id: UserId,
        name: String,
        role: ElementId,
    },
    SetUserRole {
        user: UserId,
        role: ElementId,
    },
    SetPermission {
        role: ElementId,
        permission: Permission,
        allowed: bool,
    },
}
