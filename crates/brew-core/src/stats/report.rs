//! El reporte de una corrida como el de Arena: Entidades, Recursos, Colas, Procesos e
//! Inventario. Cada fila tiene una clave estable (`categoría/sujeto/medida`) que un experimento
//! elige como variable de respuesta. Las filas salen del proyecto (todo Create, Process,
//! equipo y material aparece aunque aún no tenga datos) y los valores de lo medido.

use super::{EntityStats, EquipmentStats};
use crate::equipment::EquipmentState;
use crate::id::ElementId;
use crate::plant::Plant;
use crate::sequence::{NodeStats, PLAIN_ENTITY, StepKind, ValueClass};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Entities,
    Resources,
    Queues,
    Processes,
    Inventory,
    /// OEE, fallas y paros por equipo (ADR 0012).
    Oee,
    /// Vehículos, bandas y flota (ADR 0015).
    Transport,
}

impl Category {
    pub const ALL: [Self; 7] = [
        Self::Entities,
        Self::Resources,
        Self::Queues,
        Self::Processes,
        Self::Inventory,
        Self::Oee,
        Self::Transport,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Entities => "Entidades",
            Self::Resources => "Recursos",
            Self::Queues => "Colas",
            Self::Processes => "Procesos",
            Self::Inventory => "Inventario",
            Self::Oee => "OEE y paros",
            Self::Transport => "Transporte",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub category: Category,
    /// Tipo de entidad, recurso, paso o material, como se muestra.
    pub subject: String,
    pub metric: &'static str,
    pub key: String,
    pub value: f64,
    pub unit: &'static str,
}

impl Row {
    /// «Sujeto · medida (unidad)», para etiquetas de variables.
    pub fn label(&self) -> String {
        if self.unit.is_empty() {
            format!("{} · {}", self.subject, self.metric)
        } else {
            format!("{} · {} ({})", self.subject, self.metric, self.unit)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Report {
    pub rows: Vec<Row>,
    /// s medidos.
    pub time_s: f64,
}

impl Report {
    pub fn value(&self, key: &str) -> Option<f64> {
        self.rows.iter().find(|r| r.key == key).map(|r| r.value)
    }

    pub fn of(&self, c: Category) -> impl Iterator<Item = &Row> {
        self.rows.iter().filter(move |r| r.category == c)
    }

    pub(super) fn push(
        &mut self,
        category: Category,
        id: &str,
        subject: &str,
        metric: (&'static str, &str, &'static str),
        value: f64,
    ) {
        let (label, key, unit) = metric;
        self.rows.push(Row {
            category,
            subject: subject.to_string(),
            metric: label,
            key: format!("{}/{id}/{key}", tag(category)),
            value: if value.is_finite() { value } else { 0.0 },
            unit,
        });
    }
}

fn tag(c: Category) -> &'static str {
    match c {
        Category::Entities => "ent",
        Category::Resources => "rec",
        Category::Queues => "cola",
        Category::Processes => "paso",
        Category::Inventory => "inv",
        Category::Oee => "oee",
        Category::Transport => "trn",
    }
}

fn entities(r: &mut Report, kind: &str, s: &EntityStats, hours: f64) {
    let c = Category::Entities;
    r.push(
        c,
        kind,
        kind,
        ("Salidas", "salidas", ""),
        f64::from(s.exits),
    );
    let per_hour = if hours > 0.0 {
        f64::from(s.exits) / hours
    } else {
        0.0
    };
    r.push(
        c,
        kind,
        kind,
        ("Salidas por hora", "por_hora", "1/h"),
        per_hour,
    );
    r.push(
        c,
        kind,
        kind,
        ("Tiempo en el sistema", "lead", "s"),
        s.lead.mean(),
    );
    r.push(
        c,
        kind,
        kind,
        ("Tiempo en el sistema máx.", "lead_max", "s"),
        s.lead.max,
    );
    r.push(
        c,
        kind,
        kind,
        ("Espera en cola", "cola", "s"),
        s.queue.mean(),
    );
    for (v, key) in ValueClass::ALL
        .iter()
        .zip(["va", "nva", "transfer", "espera", "otro"])
    {
        r.push(c, kind, kind, (v.label(), key, "s"), s.class(*v).mean());
    }
}

fn equipment(r: &mut Report, id: &ElementId, tag: &str, s: &EquipmentStats) {
    let c = Category::Resources;
    let pct = |st| 100.0 * s.share(st);
    r.push(
        c,
        &id.0,
        tag,
        ("Utilización", "uso", "%"),
        pct(EquipmentState::On),
    );
    r.push(
        c,
        &id.0,
        tag,
        ("Ocioso", "ocioso", "%"),
        pct(EquipmentState::Off),
    );
    r.push(
        c,
        &id.0,
        tag,
        ("En falla", "falla", "%"),
        pct(EquipmentState::Fault),
    );
    let held = pct(EquipmentState::Blocked) + pct(EquipmentState::Pending);
    r.push(
        c,
        &id.0,
        tag,
        ("Bloqueado o esperando", "retenido", "%"),
        held,
    );
    r.push(
        c,
        &id.0,
        tag,
        ("En mantenimiento", "mantenimiento", "%"),
        pct(EquipmentState::Maintenance),
    );
    r.push(
        c,
        &id.0,
        tag,
        ("Fuera de turno", "fuera_turno", "%"),
        pct(EquipmentState::OffShift),
    );
    r.push(
        c,
        &id.0,
        tag,
        ("Arranques", "arranques", ""),
        f64::from(s.starts),
    );
}

fn node(r: &mut Report, id: &str, name: &str, kind: StepKind, capacity: u32, s: &NodeStats) {
    if kind == StepKind::Module {
        let c = Category::Resources;
        let util = 100.0 * s.busy.mean() / f64::from(capacity.max(1));
        r.push(c, id, name, ("Utilización", "uso", "%"), util);
        r.push(
            c,
            id,
            name,
            ("En uso promedio", "en_uso", ""),
            s.busy.mean(),
        );
        r.push(
            c,
            id,
            name,
            ("Veces usado", "veces", ""),
            f64::from(s.entered),
        );
    }
    if matches!(
        kind,
        StepKind::Module | StepKind::Batch | StepKind::Transport
    ) {
        let c = Category::Queues;
        r.push(c, id, name, ("Espera", "espera", "s"), s.wait.mean());
        r.push(c, id, name, ("Espera máx.", "espera_max", "s"), s.wait.max);
        r.push(
            c,
            id,
            name,
            ("En cola promedio", "largo", ""),
            s.queue.mean(),
        );
        r.push(c, id, name, ("En cola máx.", "largo_max", ""), s.queue.max);
        if s.balked + s.reneged > 0 {
            let arrived = f64::from(s.entered.max(1));
            let (b, n) = (f64::from(s.balked), f64::from(s.reneged));
            r.push(c, id, name, ("No se formaron", "abandonos", ""), b);
            r.push(c, id, name, ("Renunciaron en la fila", "renuncias", ""), n);
            r.push(
                c,
                id,
                name,
                ("Perdidas", "perdidas", "%"),
                100.0 * (b + n) / arrived,
            );
        }
    }
    let c = Category::Processes;
    r.push(
        c,
        id,
        name,
        ("Entradas", "entradas", ""),
        f64::from(s.entered),
    );
    r.push(
        c,
        id,
        name,
        ("Tiempo en el paso", "proceso", "s"),
        s.process.mean(),
    );
    r.push(c, id, name, ("Espera", "espera", "s"), s.wait.mean());
}

/// El reporte de `plant`; los nodos son los de `sequence` (la de la corrida si no se da).
pub fn report(plant: &Plant, sequence: Option<&ElementId>) -> Report {
    let p = &plant.project;
    let run = plant.run();
    let seq_id = sequence.or(run.map(|r| &r.sequence_id));
    let seq = seq_id.and_then(|id| p.sequence(id));
    let mine = run.filter(|r| Some(&r.sequence_id) == seq_id);
    let measured = mine.map_or(0.0, |r| r.measured_s());
    let mut out = Report {
        time_s: plant.stats().time_s.max(measured),
        ..Report::default()
    };
    // Tipos de entidad: un Create por tipo, «Entidad» si la secuencia no tiene Create.
    let mut kinds: Vec<String> = seq
        .map(|s| {
            s.steps
                .iter()
                .filter(|st| st.kind == StepKind::Create)
                .map(|st| st.label.clone())
                .collect()
        })
        .unwrap_or_default();
    if seq.is_some() && kinds.is_empty() {
        kinds.push(PLAIN_ENTITY.into());
    }
    if let Some(r) = mine {
        kinds.extend(
            r.entity_stats
                .keys()
                .filter(|k| !kinds.contains(k))
                .cloned()
                .collect::<Vec<_>>(),
        );
    }
    let empty = EntityStats::default();
    for k in &kinds {
        let s = mine.and_then(|r| r.entity_stats.get(k)).unwrap_or(&empty);
        entities(&mut out, k, s, measured / 3600.0);
    }
    if seq.is_some() {
        let c = Category::Entities;
        let wip = mine.map(|r| r.wip).unwrap_or_default();
        out.push(
            c,
            "sistema",
            "Sistema",
            ("En proceso promedio (WIP)", "wip", ""),
            wip.mean(),
        );
        out.push(
            c,
            "sistema",
            "Sistema",
            ("En proceso máx.", "wip_max", ""),
            wip.max,
        );
    }
    let none = NodeStats::default();
    for (i, st) in seq
        .map(|s| s.steps.as_slice())
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        let s = mine.and_then(|r| r.stats.get(i)).unwrap_or(&none);
        node(
            &mut out,
            &st.id.0,
            if st.label.trim().is_empty() {
                st.kind.label()
            } else {
                &st.label
            },
            st.kind,
            st.params.capacity,
            s,
        );
    }
    let blank = EquipmentStats::default();
    for e in &p.equipment {
        let s = plant.stats().equipment.get(&e.id).unwrap_or(&blank);
        equipment(&mut out, &e.id, &e.tag, s);
    }
    super::oee_rows::rows(&mut out, plant);
    for m in &p.inventory.materials {
        let c = Category::Inventory;
        let s = plant
            .stats()
            .materials
            .get(&m.id)
            .cloned()
            .unwrap_or_default();
        let (id, name) = (m.id.0.as_str(), m.name.as_str());
        let unit = m.unit.symbol();
        out.push(
            c,
            id,
            name,
            ("Nivel promedio", "nivel", unit),
            s.level.mean(),
        );
        out.push(c, id, name, ("Nivel mínimo", "min", unit), s.level.min);
        out.push(c, id, name, ("Nivel máximo", "max", unit), s.level.max);
        out.push(c, id, name, ("Nivel final", "final", unit), s.level.last);
        out.push(
            c,
            id,
            name,
            ("Veces bajo el reorden", "bajo_reorden", ""),
            f64::from(s.below),
        );
    }
    super::supply_rows::rows(&mut out, plant);
    super::transport_rows::rows(&mut out, plant);
    out
}
