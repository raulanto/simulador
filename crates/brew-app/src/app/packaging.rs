//! Acciones de la pestaña «Línea de envasado» (ADR 0013): empezar y parar la línea con
//! `Command::Packaging`; la configuración se edita con `doc_edit::<Packaging>`.

use brew_core::Command;
use brew_core::packaging::PackagingCommand;

use super::PlantWindow;

impl PlantWindow {
    pub fn packaging_start(&mut self) {
        self.run(Command::Packaging(PackagingCommand::Start { liters: None }));
    }

    pub fn packaging_stop(&mut self) {
        self.run(Command::Packaging(PackagingCommand::Stop));
    }
}
