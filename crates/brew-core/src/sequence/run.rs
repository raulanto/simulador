use crate::id::ElementId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    Running,
    Paused,
    WaitingOperator,
    /// Un nodo de autorización espera a un supervisor.
    WaitingAuthorization,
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
            Self::WaitingAuthorization => "Espera autorización",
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
    /// Intentos repetidos del paso actual (`OnFail::Retry`).
    pub attempts: u32,
    /// Pasos ya completados, en orden; el diagrama los marca.
    pub done: Vec<usize>,
    /// Paso donde falló, si falló.
    pub failed: Option<usize>,
    /// Si ya se aplicaron las acciones del paso actual.
    pub(crate) entered: bool,
    /// Lo que encendió la secuencia, para apagarlo si se detiene o se aborta.
    pub(crate) turned_on: Vec<ElementId>,
}

impl SequenceRun {
    pub(crate) fn new(sequence_id: ElementId, start: usize) -> Self {
        Self {
            sequence_id,
            step: start,
            step_elapsed_s: 0.0,
            status: RunStatus::Running,
            attempts: 0,
            done: Vec::new(),
            failed: None,
            entered: false,
            turned_on: Vec::new(),
        }
    }

    /// Pasa al paso `to`; `None` (fin) deja el índice fuera de la lista.
    pub(crate) fn jump(&mut self, to: Option<usize>) {
        self.done.push(self.step);
        self.step = to.unwrap_or(usize::MAX);
        self.attempts = 0;
        self.restart();
    }

    /// Vuelve a entrar al paso actual.
    pub(crate) fn restart(&mut self) {
        self.step_elapsed_s = 0.0;
        self.entered = false;
    }
}
