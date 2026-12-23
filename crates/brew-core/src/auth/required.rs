//! Qué permiso pide cada orden. `None`: cualquiera puede (el paro de emergencia, por ejemplo).

use super::{AuthCommand, Permission};
use crate::command::{Command, EditCommand};
use crate::interlock::InterlockCommand;
use crate::materials::InventoryCommand;

pub fn required(command: &Command) -> Option<Permission> {
    use Permission::*;
    Some(match command {
        Command::TurnOn { .. }
        | Command::TurnOff { .. }
        | Command::StartSequence { .. }
        | Command::PauseSequence
        | Command::ResumeSequence
        | Command::ContinueSequence
        | Command::AbortSequence
        | Command::InjectFault { .. }
        | Command::ResetFault { .. }
        | Command::SetSensorFault { .. }
        | Command::Pipe(_)
        | Command::Electrical(_)
        | Command::Interlock(InterlockCommand::Reset { .. }) => OperateEquipment,
        Command::Interlock(_) => BypassInterlocks,
        Command::Edit(EditCommand::SetAlarms { .. }) => EditAlarms,
        Command::Edit(EditCommand::SetCosts { .. }) => EditCosts,
        Command::Edit(EditCommand::SetManufacturing { .. }) | Command::RunMaintenance { .. } => {
            Maintenance
        }
        Command::Packaging(_) => ManageBatches,
        Command::Edit(EditCommand::SetPackaging { .. }) => EditRules,
        Command::Supply(_) => ManageBatches,
        Command::Transport(_) => ManageBatches,
        Command::Edit(EditCommand::SetReplenishment { .. }) => EditRules,
        Command::Edit(EditCommand::SetTransport { .. }) => EditRules,
        Command::Edit(EditCommand::SetModules { .. }) => ManageModules,
        // Correr réplicas es simular, como operar en modo prueba.
        Command::Edit(EditCommand::RecordExperimentRun { .. }) => OperateEquipment,
        Command::Edit(
            EditCommand::SetExperiment { .. }
            | EditCommand::RemoveExperiment { .. }
            | EditCommand::SetFormula { .. }
            | EditCommand::RemoveFormula { .. }
            | EditCommand::SetSpreadsheet { .. }
            | EditCommand::RemoveSpreadsheet { .. }
            | EditCommand::SetCells { .. }
            | EditCommand::ShiftSheet { .. },
        ) => EditRules,
        Command::Edit(
            EditCommand::SetWarehouse { .. }
            | EditCommand::RemoveWarehouse { .. }
            | EditCommand::SetMaterialClass { .. }
            | EditCommand::RemoveMaterialClass { .. }
            | EditCommand::AssignMaterialClass { .. },
        ) => AdjustInventory,
        Command::Edit(
            EditCommand::SetSequence { .. }
            | EditCommand::RemoveSequence { .. }
            | EditCommand::SetSensor { .. }
            | EditCommand::SetInterlock { .. }
            | EditCommand::RemoveInterlock { .. }
            | EditCommand::SetStages { .. },
        )
        | Command::Calibrate { .. }
        | Command::SetMode { .. } => EditRules,
        Command::Edit(_) | Command::Undo | Command::Redo => EditPlan,
        Command::AcknowledgeAlert { .. } => AcknowledgeAlerts,
        Command::ForceStage { .. } | Command::ForceStep | Command::SkipToStep { .. } => ForceStage,
        Command::ResetEmergency => ResetEmergency,
        Command::EmergencyStop | Command::ResetSimulation => return None,
        Command::Inventory(i) => match i {
            InventoryCommand::Receive { .. } => ReceiveMaterial,
            InventoryCommand::Inspect { .. } => InspectMaterial,
            InventoryCommand::Adjust { .. }
            | InventoryCommand::Return { .. }
            | InventoryCommand::Transfer { .. } => AdjustInventory,
        },
        Command::Batch(_) => ManageBatches,
        Command::Auth(AuthCommand::Resolve { .. }) => AuthorizeCritical,
        Command::Auth(_) => ManageUsers,
    })
}
