//! Un bloque de configuración del proyecto que se edita entero con un `EditCommand` (con
//! deshacer): manufactura (ADR 0012), la línea de envasado (ADR 0013) e inventario y compras
//! (ADR 0014).

use brew_core::manufacturing::Manufacturing;
use brew_core::packaging::Packaging;
use brew_core::supply::Supply;
use brew_core::transport::Transport;
use brew_core::{Command, EditCommand, Project};

use super::PlantWindow;
use super::maintenance::read_number;

pub trait Doc: Clone + PartialEq + 'static {
    fn of(p: &Project) -> &Self;
    fn command(self) -> Command;
}

impl Doc for Manufacturing {
    fn of(p: &Project) -> &Self {
        &p.manufacturing
    }

    fn command(self) -> Command {
        Command::Edit(EditCommand::SetManufacturing {
            manufacturing: Box::new(self),
        })
    }
}

impl Doc for Packaging {
    fn of(p: &Project) -> &Self {
        &p.packaging
    }

    fn command(self) -> Command {
        Command::Edit(EditCommand::SetPackaging {
            packaging: Box::new(self),
        })
    }
}

impl Doc for Supply {
    fn of(p: &Project) -> &Self {
        &p.supply
    }

    fn command(self) -> Command {
        Command::Edit(EditCommand::SetReplenishment {
            supply: Box::new(self),
        })
    }
}

impl Doc for Transport {
    fn of(p: &Project) -> &Self {
        &p.transport
    }

    fn command(self) -> Command {
        Command::Edit(EditCommand::SetTransport {
            transport: Box::new(self),
        })
    }
}

impl PlantWindow {
    pub fn doc_edit<T: Doc>(&mut self, f: impl FnOnce(&mut T)) {
        let Ok(plant) = &self.plant else { return };
        let before = T::of(&plant.project);
        let mut d = before.clone();
        f(&mut d);
        if &d != before {
            self.run(d.command());
        }
    }

    /// Un número escrito en un campo; si no se lee, el motivo en la barra.
    pub fn doc_number<T: Doc>(&mut self, text: &str, f: impl FnOnce(&mut T, f64)) {
        match read_number(text) {
            Some(v) => self.doc_edit(|d| f(d, v)),
            None => self.status = Some(format!("«{text}» no es un número")),
        }
    }
}
