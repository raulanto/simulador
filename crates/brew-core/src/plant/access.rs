//! Permisos, solicitudes de autorización y gestión de usuarios y roles.

use super::{Change, PLANT_SOURCE, Plant};
use crate::auth::{AuthCommand, Permission, User, required};
use crate::command::{Command, CommandError};
use crate::equipment::EquipmentState;
use crate::event::{AccessEvent, EventKind, UserId};
use crate::id::ElementId;

/// Arranque pedido por alguien sin permiso para autorizarlo; espera a quien lo tenga.
#[derive(Debug, Clone, PartialEq)]
pub struct AuthorizationRequest {
    pub id: ElementId,
    pub equipment_id: ElementId,
    pub by: UserId,
    pub sim_time_s: f64,
}

impl Plant {
    pub fn requests(&self) -> &[AuthorizationRequest] {
        &self.requests
    }

    /// Si `user` puede `p`. Un proyecto sin usuarios (fixtures o archivos sin migrar) no
    /// restringe nada; los archivos migrados traen los roles base.
    pub fn can(&self, user: &UserId, p: Permission) -> bool {
        if self.project.users.is_empty() {
            return true;
        }
        self.project
            .user(user)
            .and_then(|u| self.project.role(&u.role))
            .is_some_and(|r| r.allows(p))
    }

    pub(super) fn check_permission(
        &self,
        command: &Command,
        user: &UserId,
    ) -> Result<(), CommandError> {
        if self.project.users.is_empty() {
            return Ok(());
        }
        let u = self
            .project
            .user(user)
            .ok_or_else(|| CommandError::UnknownUser(user.0.clone()))?;
        if let Some(p) = self
            .sequence_needs(command)
            .into_iter()
            .find(|p| !self.can(user, *p))
        {
            return Err(CommandError::Denied {
                user: u.name.clone(),
                permission: p.label(),
            });
        }
        match required(command) {
            _ if (self.starts_critical(command) || self.authorizes_step(command))
                && !self.can(user, Permission::AuthorizeCritical) =>
            {
                Err(CommandError::Denied {
                    user: u.name.clone(),
                    permission: Permission::AuthorizeCritical.label(),
                })
            }
            Some(p) if !self.can(user, p) => Err(CommandError::Denied {
                user: u.name.clone(),
                permission: p.label(),
            }),
            _ => Ok(()),
        }
    }

    /// Continuar una secuencia detenida en un nodo de autorización es autorizarla.
    fn authorizes_step(&self, command: &Command) -> bool {
        matches!(command, Command::ContinueSequence)
            && self
                .run
                .as_ref()
                .is_some_and(|r| r.status == crate::sequence::RunStatus::WaitingAuthorization)
    }

    /// Los nodos que tocan el almacén o los lotes piden, al arrancar, el permiso de esa orden.
    fn sequence_needs(&self, command: &Command) -> Vec<Permission> {
        use crate::sequence::{Disposal, StepKind};
        let Command::StartSequence { sequence_id } = command else {
            return Vec::new();
        };
        let Some(s) = self.project.sequence(sequence_id) else {
            return Vec::new();
        };
        s.steps
            .iter()
            .filter_map(|st| match st.kind {
                StepKind::Create if st.params.material_id.is_some() => {
                    Some(Permission::ReceiveMaterial)
                }
                StepKind::Storage if st.params.inspection.is_some() => {
                    Some(Permission::InspectMaterial)
                }
                StepKind::Dispose if st.params.disposal == Disposal::Rejected => {
                    Some(Permission::InspectMaterial)
                }
                StepKind::Dispose if st.params.disposal == Disposal::Returned => {
                    Some(Permission::AdjustInventory)
                }
                StepKind::Batch if st.params.recipe_id.is_some() => Some(Permission::ManageBatches),
                StepKind::Transport => Some(Permission::ManageBatches),
                _ => None,
            })
            .collect()
    }

    /// Una secuencia que enciende equipo crítico lo hace sin pedir: arrancarla ya es autorizarla.
    fn starts_critical(&self, command: &Command) -> bool {
        let Command::StartSequence { sequence_id } = command else {
            return false;
        };
        let critical = |id: &ElementId| {
            self.project
                .equipment(id)
                .is_some_and(|e| e.requires_authorization)
        };
        self.project.sequence(sequence_id).is_some_and(|s| {
            let actions = s
                .steps
                .iter()
                .flat_map(|st| &st.actions)
                .filter(|a| a.turn_on);
            let resources = s.steps.iter().filter_map(|st| st.params.resource.as_ref());
            actions
                .map(|a| &a.equipment_id)
                .chain(resources)
                .any(critical)
        })
    }

    /// Encender: si el equipo requiere autorización y quien lo pide no puede darla, queda
    /// «esperando autorización» con una solicitud.
    pub(super) fn turn_on(&mut self, id: &ElementId) -> Result<Change, CommandError> {
        let user = self.actor.clone().unwrap_or(UserId(PLANT_SOURCE.into()));
        let needs = self
            .project
            .equipment(id)
            .is_some_and(|e| e.requires_authorization);
        if !needs || self.can(&user, Permission::AuthorizeCritical) {
            return self.operate(id, EquipmentState::On);
        }
        // Mismas comprobaciones que al encender, para no pedir lo imposible.
        let (source, _) = self.operate(id, EquipmentState::On)?;
        self.set_state(id, EquipmentState::Pending);
        self.next_request += 1;
        let request = ElementId::new(format!("S-{:03}", self.next_request));
        self.requests.push(AuthorizationRequest {
            id: request.clone(),
            equipment_id: id.clone(),
            by: user.clone(),
            sim_time_s: self.sim_time_s,
        });
        let by = self
            .project
            .user(&user)
            .map_or(user.0.clone(), |u| u.name.clone());
        Ok((
            source,
            EventKind::Access(AccessEvent::AuthorizationRequested { request, by }),
        ))
    }

    pub(super) fn access(&mut self, c: &AuthCommand) -> Result<Change, CommandError> {
        let plant = ElementId::new(PLANT_SOURCE);
        match c {
            AuthCommand::Resolve {
                request_id,
                approve,
            } => {
                let at = self
                    .requests
                    .iter()
                    .position(|r| &r.id == request_id)
                    .ok_or_else(|| CommandError::UnknownRequest(request_id.clone()))?;
                let id = self.requests[at].equipment_id.clone();
                if *approve {
                    // Pending → On con las comprobaciones de siempre.
                    self.set_state(&id, EquipmentState::Off);
                    if let Err(e) = self.operate(&id, EquipmentState::On) {
                        self.set_state(&id, EquipmentState::Pending);
                        return Err(e);
                    }
                } else {
                    self.set_state(&id, EquipmentState::Off);
                }
                self.requests.remove(at);
                let kind = AccessEvent::AuthorizationResolved {
                    request: request_id.clone(),
                    approved: *approve,
                };
                Ok((id, EventKind::Access(kind)))
            }
            AuthCommand::AddUser { id, name, role } => {
                let role_name = self.role_name(role)?;
                let name = name.trim();
                if name.is_empty() || id.0.trim().is_empty() || self.project.user(id).is_some() {
                    return Err(CommandError::InvalidUser(id.0.clone()));
                }
                self.project.users.push(User {
                    id: id.clone(),
                    name: name.into(),
                    role: role.clone(),
                });
                let kind = AccessEvent::UserAdded {
                    name: name.into(),
                    role: role_name,
                };
                Ok((plant, EventKind::Access(kind)))
            }
            AuthCommand::SetUserRole { user, role } => {
                let role_name = self.role_name(role)?;
                let before = self.project.clone();
                let u = self
                    .project
                    .users
                    .iter_mut()
                    .find(|u| &u.id == user)
                    .ok_or_else(|| CommandError::UnknownUser(user.0.clone()))?;
                u.role = role.clone();
                let name = u.name.clone();
                self.keep_an_admin(before)?;
                Ok((
                    plant,
                    EventKind::Access(AccessEvent::UserRoleChanged {
                        name,
                        role: role_name,
                    }),
                ))
            }
            AuthCommand::SetPermission {
                role,
                permission,
                allowed,
            } => {
                let before = self.project.clone();
                let r = self
                    .project
                    .roles
                    .iter_mut()
                    .find(|r| &r.id == role)
                    .ok_or_else(|| CommandError::UnknownRole(role.clone()))?;
                r.permissions.retain(|p| p != permission);
                if *allowed {
                    r.permissions.push(*permission);
                    r.permissions.sort();
                }
                let name = r.name.clone();
                self.keep_an_admin(before)?;
                let kind = AccessEvent::PermissionChanged {
                    role: name,
                    permission: *permission,
                    allowed: *allowed,
                };
                Ok((plant, EventKind::Access(kind)))
            }
        }
    }

    fn role_name(&self, role: &ElementId) -> Result<String, CommandError> {
        self.project
            .role(role)
            .map(|r| r.name.clone())
            .ok_or_else(|| CommandError::UnknownRole(role.clone()))
    }

    /// Deshace el cambio si nadie queda con «Gestionar usuarios».
    fn keep_an_admin(&mut self, before: crate::project::Project) -> Result<(), CommandError> {
        let any = self
            .project
            .users
            .iter()
            .any(|u| self.can(&u.id, Permission::ManageUsers));
        if !any {
            self.project = before;
            return Err(CommandError::LastAdmin);
        }
        // Sin nadie que administre módulos, uno apagado no se podría volver a encender.
        let modules = |p: &crate::project::Project| {
            p.roles.iter().any(|r| r.allows(Permission::ManageModules))
        };
        if modules(&before) && !modules(&self.project) {
            self.project = before;
            return Err(CommandError::InvalidParameter(
                "al menos un rol debe conservar «Administrar módulos»".into(),
            ));
        }
        Ok(())
    }
}
