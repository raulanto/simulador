//! Barra de actividad derecha: qué muestra el panel derecho. Reemplaza a la franja de proceso
//! de arriba (sus pestañas son hoy vistas de este panel). Para agregar una vista: una variante
//! aquí, su id, nombre e icono, y su página en `views::right_bar`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RightView {
    /// Lo elegido en el plano: equipo o tubería.
    #[default]
    Inspector,
    /// Etapas paso a paso: condiciones, secuencia de la etapa y forzar.
    Process,
    /// La secuencia en marcha y sus controles.
    Sequences,
    /// Alertas abiertas y recientes.
    Alerts,
    /// Tablero de operación (antes en la barra izquierda).
    Board,
    /// Interbloqueos con su estado (antes en la barra izquierda).
    Interlocks,
}

impl RightView {
    pub const ALL: [RightView; 6] = [
        RightView::Inspector,
        RightView::Process,
        RightView::Sequences,
        RightView::Alerts,
        RightView::Board,
        RightView::Interlocks,
    ];

    pub fn id(self) -> &'static str {
        match self {
            RightView::Inspector => "inspector",
            RightView::Process => "proceso",
            RightView::Sequences => "secuencia",
            RightView::Alerts => "alertas",
            // Los mismos ids que tenían a la izquierda: lo guardado se reconoce.
            RightView::Board => "tablero",
            RightView::Interlocks => "interbloqueos",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            RightView::Inspector => "Inspector (lo elegido)",
            RightView::Process => "Proceso: etapas paso a paso",
            RightView::Sequences => "Secuencia en marcha",
            RightView::Alerts => "Alertas",
            RightView::Board => "Tablero",
            RightView::Interlocks => "Interbloqueos",
        }
    }

    pub fn from_id(id: &str) -> Option<RightView> {
        RightView::ALL.into_iter().find(|v| v.id() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_view_round_trips_its_id() {
        for v in RightView::ALL {
            assert_eq!(RightView::from_id(v.id()), Some(v));
        }
        assert_eq!(RightView::from_id("franja"), None);
    }
}
