//! Clase de tiempo de un paso, como la asignación de Arena: lo que la entidad pasa en él cuenta
//! como valor agregado, sin valor agregado, transferencia, espera u otro. Sin elegir, la clase
//! sale del tipo de nodo.

use serde::{Deserialize, Serialize};

use super::{Step, StepKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValueClass {
    ValueAdded,
    NonValueAdded,
    Transfer,
    Wait,
    Other,
}

impl ValueClass {
    pub const ALL: [Self; 5] = [
        Self::ValueAdded,
        Self::NonValueAdded,
        Self::Transfer,
        Self::Wait,
        Self::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ValueAdded => "Valor agregado",
            Self::NonValueAdded => "Sin valor agregado",
            Self::Transfer => "Transferencia",
            Self::Wait => "Espera",
            Self::Other => "Otro",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// Lo de Arena: procesar agrega valor; retardos y lotes esperan; capturas, documentos y
    /// autorizaciones no agregan valor; lo instantáneo es «otro».
    pub fn default_for(kind: StepKind) -> Self {
        match kind {
            StepKind::Process | StepKind::Module | StepKind::Preparation => Self::ValueAdded,
            StepKind::Delay | StepKind::Batch => Self::Wait,
            StepKind::Data
            | StepKind::ManualInput
            | StepKind::Document
            | StepKind::Authorization
            | StepKind::Storage
            | StepKind::Transport => Self::NonValueAdded,
            _ => Self::Other,
        }
    }
}

impl Step {
    /// La clase elegida en el paso o la de su tipo.
    pub fn value_class(&self) -> ValueClass {
        self.params
            .value
            .unwrap_or_else(|| ValueClass::default_for(self.kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_class_comes_from_the_kind_unless_chosen() {
        let mut s = Step::new("n1", StepKind::Module, "Servidor");
        assert_eq!(s.value_class(), ValueClass::ValueAdded);
        s.params.value = Some(ValueClass::Transfer);
        assert_eq!(s.value_class(), ValueClass::Transfer);
        assert_eq!(ValueClass::default_for(StepKind::Delay), ValueClass::Wait);
    }
}
