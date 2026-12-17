use crate::id::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    Running,
    Paused,
    WaitingOperator,
    Finished,
    Aborted,
    Failed,
}

impl RunStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Running => "En marcha",
            Self::Paused => "En pausa",
            Self::WaitingOperator => "Espera al operador",
            Self::Finished => "Terminada",
            Self::Aborted => "Abortada",
            Self::Failed => "Falló",
        }
    }

    /// Ya no avanza: se puede iniciar otra.
    pub fn is_over(self) -> bool {
        matches!(self, Self::Finished | Self::Aborted | Self::Failed)
    }
}

/// Una ejecución de secuencia. El reloj del paso solo corre en marcha.
#[derive(Debug, Clone, PartialEq)]
pub struct SequenceRun {
    pub sequence_id: ElementId,
    pub step: usize,
    pub step_elapsed_s: f64,
    pub status: RunStatus,
    /// Si ya se aplicaron las acciones del paso actual.
    pub(crate) entered: bool,
    /// Lo que encendió la secuencia, para apagarlo si se detiene o se aborta.
    pub(crate) turned_on: Vec<ElementId>,
}

impl SequenceRun {
    pub(crate) fn new(sequence_id: ElementId) -> Self {
        Self {
            sequence_id,
            step: 0,
            step_elapsed_s: 0.0,
            status: RunStatus::Running,
            entered: false,
            turned_on: Vec::new(),
        }
    }

    pub(crate) fn next_step(&mut self) {
        self.step += 1;
        self.step_elapsed_s = 0.0;
        self.entered = false;
    }
}
