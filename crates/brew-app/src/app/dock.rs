//! Panel inferior al estilo de las terminales: grupos lado a lado (dividir), cada uno con sus
//! pestañas. Una vista nueva solo se agrega a `ViewKind`; las fases siguientes registran ahí las
//! suyas (materiales, indicadores…). El estado vive mientras la app está abierta.

use ely_gpui_component::{forms::TextInput, primitives::IconName};
use gpui::{Entity, Subscription};

use crate::views::LogView;

/// Vistas que se pueden abrir en el panel inferior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewKind {
    Log,
    Alerts,
    Sensors,
    Terminal,
    Movements,
    Kpis,
    Requests,
    Instruments,
    DesignProblems,
}

impl ViewKind {
    pub const ALL: [ViewKind; 9] = [
        Self::Log,
        Self::Alerts,
        Self::Sensors,
        Self::Terminal,
        Self::Movements,
        Self::Kpis,
        Self::Requests,
        Self::Instruments,
        Self::DesignProblems,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Log => "Bitácora",
            Self::Alerts => "Alertas",
            Self::Sensors => "Sensores",
            Self::Terminal => "Consola",
            Self::Movements => "Movimientos",
            Self::Kpis => "KPIs",
            Self::Requests => "Solicitudes",
            Self::Instruments => "Estado de instrumentos",
            Self::DesignProblems => "Problemas de diseño",
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            Self::Log => IconName::FileText,
            Self::Alerts => IconName::Bell,
            Self::Sensors => IconName::Gauge,
            Self::Terminal => IconName::Terminal,
            Self::Movements => IconName::History,
            Self::Kpis => IconName::ChartColumn,
            Self::Requests => IconName::Inbox,
            Self::Instruments => IconName::Table,
            Self::DesignProblems => IconName::TriangleAlert,
        }
    }
}

/// Una línea de la consola de órdenes.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    Typed(String),
    Answer(String),
    Error(String),
}

/// Campos de texto de una pestaña; se crean al pintarla, porque necesitan la ventana.
pub struct Fields {
    /// Buscador de la bitácora o entrada de la consola.
    pub text: Entity<TextInput>,
    pub _events: Subscription,
}

pub struct Tab {
    pub id: u32,
    pub kind: ViewKind,
    /// Filtro y pausa de la bitácora.
    pub log: LogView,
    /// Lo anterior a este evento no se muestra («limpiar»); la bitácora no cambia.
    pub cleared: Option<u64>,
    pub fields: Option<Fields>,
    /// Orden de la tabla de instrumentos: columna y si va de mayor a menor.
    pub sort: Option<(usize, bool)>,
    pub said: Vec<Said>,
    pub history: Vec<String>,
    /// Posición al recorrer el historial con las flechas; `history.len()` es la línea nueva.
    pub back: usize,
}

impl Tab {
    fn new(id: u32, kind: ViewKind) -> Self {
        Self {
            id,
            kind,
            log: LogView::default(),
            cleared: None,
            fields: None,
            sort: None,
            said: Vec::new(),
            history: Vec::new(),
            back: 0,
        }
    }
}

pub struct Group {
    pub tabs: Vec<Tab>,
    pub active: usize,
}

pub struct Dock {
    pub groups: Vec<Group>,
    /// Grupo enfocado: ahí se abren las vistas nuevas y desde ahí se divide.
    pub focus: usize,
    /// Ocupa el alto de la zona de trabajo.
    pub max: bool,
    next: u32,
}

impl Default for Dock {
    /// Como antes: alertas a la izquierda y bitácora a la derecha.
    fn default() -> Self {
        let mut dock = Self {
            groups: Vec::new(),
            focus: 0,
            max: false,
            next: 0,
        };
        dock.split(ViewKind::Alerts);
        dock.split(ViewKind::Log);
        dock.focus = 1;
        dock
    }
}

impl Dock {
    fn tab(&mut self, kind: ViewKind) -> Tab {
        self.next += 1;
        Tab::new(self.next, kind)
    }

    /// Abre una pestaña en el grupo enfocado.
    pub fn open(&mut self, kind: ViewKind) {
        let tab = self.tab(kind);
        match self.groups.get_mut(self.focus) {
            Some(g) => {
                g.tabs.push(tab);
                g.active = g.tabs.len() - 1;
            }
            None => self.push(tab),
        }
    }

    /// Grupo nuevo a la derecha del enfocado con la vista `kind`.
    pub fn split(&mut self, kind: ViewKind) {
        let tab = self.tab(kind);
        self.push(tab);
    }

    fn push(&mut self, tab: Tab) {
        let at = (self.focus + 1).min(self.groups.len());
        self.groups.insert(
            at,
            Group {
                tabs: vec![tab],
                active: 0,
            },
        );
        self.focus = at;
    }

    /// Divide copiando la vista activa del grupo enfocado.
    pub fn split_active(&mut self) {
        let kind = self.active().map_or(ViewKind::Log, |t| t.kind);
        self.split(kind);
    }

    /// Cierra una pestaña; un grupo vacío desaparece. Devuelve si el panel quedó vacío.
    pub fn close(&mut self, id: u32) -> bool {
        for (gi, g) in self.groups.iter_mut().enumerate() {
            if let Some(i) = g.tabs.iter().position(|t| t.id == id) {
                g.tabs.remove(i);
                g.active = g.active.min(g.tabs.len().saturating_sub(1));
                if g.tabs.is_empty() {
                    self.groups.remove(gi);
                    self.focus = self.focus.min(self.groups.len().saturating_sub(1));
                }
                break;
            }
        }
        self.groups.is_empty()
    }

    pub fn close_group(&mut self, at: usize) -> bool {
        if at < self.groups.len() {
            self.groups.remove(at);
        }
        self.focus = self.focus.min(self.groups.len().saturating_sub(1));
        self.groups.is_empty()
    }

    pub fn pick(&mut self, group: usize, tab: usize) {
        if let Some(g) = self.groups.get_mut(group) {
            g.active = tab.min(g.tabs.len().saturating_sub(1));
            self.focus = group;
        }
    }

    pub fn active(&self) -> Option<&Tab> {
        self.groups
            .get(self.focus)
            .and_then(|g| g.tabs.get(g.active))
    }

    pub fn find(&mut self, id: u32) -> Option<&mut Tab> {
        self.groups
            .iter_mut()
            .flat_map(|g| g.tabs.iter_mut())
            .find(|t| t.id == id)
    }

    /// Título con número cuando hay varias pestañas de la misma vista.
    pub fn title(&self, tab: &Tab) -> String {
        let same: Vec<u32> = self
            .groups
            .iter()
            .flat_map(|g| &g.tabs)
            .filter(|t| t.kind == tab.kind)
            .map(|t| t.id)
            .collect();
        match same.iter().position(|id| *id == tab.id) {
            Some(n) if same.len() > 1 => format!("{} {}", tab.kind.title(), n + 1),
            _ => tab.kind.title().into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_like_before_and_splits_to_the_right() {
        let mut d = Dock::default();
        assert_eq!(d.groups.len(), 2);
        assert_eq!(d.active().map(|t| t.kind), Some(ViewKind::Log));
        d.pick(0, 0);
        d.split(ViewKind::Terminal);
        let kinds: Vec<_> = d.groups.iter().map(|g| g.tabs[0].kind).collect();
        assert_eq!(kinds, [ViewKind::Alerts, ViewKind::Terminal, ViewKind::Log]);
        assert_eq!(d.focus, 1);
    }

    #[test]
    fn tabs_open_in_the_focused_group_and_are_numbered() {
        let mut d = Dock::default();
        d.open(ViewKind::Log);
        assert_eq!(d.groups[1].tabs.len(), 2);
        assert_eq!(d.groups[1].active, 1);
        let titles: Vec<_> = d.groups[1].tabs.iter().map(|t| d.title(t)).collect();
        assert_eq!(titles, ["Bitácora 1", "Bitácora 2"]);
    }

    #[test]
    fn closing_the_last_tab_removes_its_group() {
        let mut d = Dock::default();
        let id = d.groups[0].tabs[0].id;
        assert!(!d.close(id));
        assert_eq!(d.groups.len(), 1);
        assert!(d.close_group(0));
    }
}
