//! Recorrido del grafo de pasos: índices de entrada y salida, ids y la conversión de una lista
//! a una cadena explícita.

use super::{DiagramPoint, Next, Sequence};
use crate::id::ElementId;

/// Separación vertical de los nodos al acomodarlos en columna, en px de diagrama.
pub const ROW: f64 = 160.0;

impl Sequence {
    pub fn index_of(&self, id: &ElementId) -> Option<usize> {
        self.steps.iter().position(|s| &s.id == id)
    }

    pub fn start_index(&self) -> Option<usize> {
        match &self.start {
            Some(id) => self.index_of(id),
            None => (!self.steps.is_empty()).then_some(0),
        }
    }

    /// Índice del paso que sigue a `i` por «Sí»; `None` = fin.
    pub fn next_index(&self, i: usize) -> Option<usize> {
        match &self.steps.get(i)?.next {
            Next::Following => (i + 1 < self.steps.len()).then_some(i + 1),
            Next::To(id) => self.index_of(id),
            Next::End => None,
        }
    }

    /// Índice de la rama «No» de `i`; `None` = fin.
    pub fn fail_index(&self, i: usize) -> Option<usize> {
        self.steps
            .get(i)?
            .fail_to
            .as_ref()
            .and_then(|id| self.index_of(id))
    }

    /// Un id de paso libre: p1, p2…
    pub fn free_step_id(&self) -> ElementId {
        (1..)
            .map(|n| ElementId::new(format!("p{n}")))
            .find(|id| self.index_of(id).is_none())
            .unwrap_or_default()
    }

    /// Da id a los pasos que no lo tienen, posición a los que no la tienen y enlaces explícitos
    /// a los que seguían al de la lista. El recorrido no cambia.
    pub fn into_graph(mut self) -> Self {
        for i in 0..self.steps.len() {
            if self.steps[i].id.0.is_empty()
                || self.steps[..i].iter().any(|s| s.id == self.steps[i].id)
            {
                self.steps[i].id = self.free_step_id();
            }
        }
        if self.start.is_none() {
            self.start = self.steps.first().map(|s| s.id.clone());
        }
        let ids: Vec<ElementId> = self.steps.iter().map(|s| s.id.clone()).collect();
        for (i, s) in self.steps.iter_mut().enumerate() {
            if s.next == Next::Following {
                s.next = ids.get(i + 1).map_or(Next::End, |id| Next::To(id.clone()));
            }
            if s.at.is_none() {
                s.at = Some(DiagramPoint {
                    x: 0.0,
                    y: ROW * (i + 1) as f64,
                });
            }
        }
        self
    }

    /// Quita el paso `id` y lo que apuntaba a él pasa a apuntar a donde él seguía.
    pub fn remove_step(&mut self, id: &ElementId) {
        let Some(i) = self.index_of(id) else { return };
        let after = self.next_index(i).map(|j| self.steps[j].id.clone());
        let removed = self.steps.remove(i);
        let bridge = after.filter(|a| a != &removed.id);
        let to = || bridge.clone().map_or(Next::End, Next::To);
        if self.start.as_ref() == Some(id) {
            self.start = bridge.clone();
        }
        for s in &mut self.steps {
            if s.next == Next::To(id.clone()) {
                s.next = to();
            }
            if s.fail_to.as_ref() == Some(id) {
                s.fail_to = bridge.clone();
            }
        }
    }
}

impl Sequence {
    /// Ids de paso únicos (los vacíos se recorren en orden y no cuentan) y enlaces a pasos que
    /// existen.
    pub fn validate_links(&self) -> Result<(), crate::error::ProjectError> {
        use crate::error::ProjectError;
        let mut seen = std::collections::HashSet::new();
        for s in self.steps.iter().filter(|s| !s.id.0.is_empty()) {
            if !seen.insert(&s.id) {
                return Err(ProjectError::DuplicateStep(self.name.clone(), s.id.clone()));
            }
        }
        let missing = |owner: &str, id: &ElementId| ProjectError::UnknownReference {
            owner: owner.into(),
            id: id.clone(),
        };
        if let Some(id) = &self.start {
            self.index_of(id).ok_or_else(|| missing(&self.name, id))?;
        }
        for s in &self.steps {
            if let Next::To(id) = &s.next {
                self.index_of(id).ok_or_else(|| missing(&s.label, id))?;
            }
            if let Some(id) = &s.fail_to {
                self.index_of(id).ok_or_else(|| missing(&s.label, id))?;
            }
        }
        Ok(())
    }
}
