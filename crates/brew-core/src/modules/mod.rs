//! Módulos activables del proyecto (ADR 0016): el registro, las reglas de dependencias, los
//! conjuntos de arranque y lo que un proyecto viejo realmente usa. Apagar un módulo no borra
//! nada: lo oculta y deja de simularlo; al volver a encenderlo, sus datos siguen ahí.

mod registry;

use std::collections::BTreeSet;

pub use registry::{
    MODULES, ModuleDef, ModuleId, Provides, Tier, def, owner_of_category, owner_of_command,
    owner_of_section, owner_of_step,
};

use crate::project::Project;

pub type ModuleSet = BTreeSet<ModuleId>;

/// `None` es un proyecto de antes de los módulos o un fixture: todo encendido.
pub fn is_on(active: Option<&ModuleSet>, id: ModuleId) -> bool {
    id.is_core() || active.is_none_or(|a| a.contains(&id))
}

/// El conjunto con el núcleo y todas las dependencias obligatorias (transitivas).
pub fn closure(set: &ModuleSet) -> ModuleSet {
    let mut out: ModuleSet = ModuleId::all().filter(|m| m.is_core()).collect();
    let mut todo: Vec<ModuleId> = set.iter().copied().collect();
    while let Some(m) = todo.pop() {
        if out.insert(m) {
            todo.extend(def(m).requires.iter().copied());
        }
    }
    out
}

/// Lo que falta encender para activar `id`, en el orden del registro.
pub fn needed_for(active: &ModuleSet, id: ModuleId) -> Vec<ModuleId> {
    let want = closure(&ModuleSet::from([id]));
    want.into_iter()
        .filter(|m| *m != id && !m.is_core() && !active.contains(m))
        .collect()
}

/// Lo que se apaga también al apagar `id`: todo lo activo que lo exige, directa o
/// indirectamente.
pub fn dependents_of(active: &ModuleSet, id: ModuleId) -> Vec<ModuleId> {
    active
        .iter()
        .copied()
        .filter(|m| *m != id && closure(&ModuleSet::from([*m])).contains(&id))
        .collect()
}

/// Enciende `id` con lo que exige.
pub fn enable(active: &ModuleSet, id: ModuleId) -> ModuleSet {
    let mut out = active.clone();
    out.insert(id);
    closure(&out)
}

/// Apaga `id` y lo que depende de él; el núcleo no se apaga.
pub fn disable(active: &ModuleSet, id: ModuleId) -> ModuleSet {
    if id.is_core() {
        return closure(active);
    }
    let gone = dependents_of(active, id);
    let kept: ModuleSet = active
        .iter()
        .copied()
        .filter(|m| *m != id && !gone.contains(m))
        .collect();
    closure(&kept)
}

/// Por qué no vale un conjunto: falta el núcleo o una dependencia.
pub fn problems(set: &ModuleSet) -> Vec<String> {
    let mut out = Vec::new();
    for m in ModuleId::all().filter(|m| m.is_core() && !set.contains(m)) {
        out.push(format!(
            "«{}» es del núcleo y siempre está activo",
            m.name()
        ));
    }
    for m in set {
        for r in def(*m).requires.iter().filter(|r| !set.contains(r)) {
            out.push(format!("«{}» necesita «{}»", m.name(), r.name()));
        }
    }
    out
}

/// Texto de la bitácora: qué se encendió y qué se apagó.
pub fn describe_change(from: Option<&ModuleSet>, to: Option<&ModuleSet>) -> String {
    let on =
        |s: Option<&ModuleSet>| -> ModuleSet { ModuleId::all().filter(|m| is_on(s, *m)).collect() };
    let (a, b) = (on(from), on(to));
    let names = |v: Vec<&ModuleId>| v.iter().map(|m| m.name()).collect::<Vec<_>>().join(", ");
    let added = names(b.difference(&a).collect());
    let removed = names(a.difference(&b).collect());
    match (added.is_empty(), removed.is_empty()) {
        (true, true) => "Módulos sin cambios".into(),
        (false, true) => format!("Módulos encendidos: {added}"),
        (true, false) => format!("Módulos apagados: {removed} (sus datos se conservan)"),
        (false, false) => {
            format!("Módulos encendidos: {added}; apagados: {removed} (sus datos se conservan)")
        }
    }
}

/// Conjuntos de arranque del asistente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Basic,
    FullProcess,
    Manufacturing,
    Services,
    All,
}

impl Preset {
    pub const ALL: [Preset; 5] = [
        Preset::Basic,
        Preset::FullProcess,
        Preset::Manufacturing,
        Preset::Services,
        Preset::All,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Preset::Basic => "Básico",
            Preset::FullProcess => "Proceso completo",
            Preset::Manufacturing => "Manufactura",
            Preset::Services => "Servicios",
            Preset::All => "Todo",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Preset::Basic => "Plano, equipos, etapas y secuencias, y la simulación.",
            Preset::FullProcess => {
                "Lo básico más sensores, alarmas, eléctrico, materiales, historial y fórmulas."
            }
            Preset::Manufacturing => {
                "Proceso completo más mantenimiento y OEE, costos, envasado y experimentos."
            }
            Preset::Services => {
                "Filas y servidores estilo Arena: secuencias, simulación, experimentos, \
                 historial, fórmulas y costos, sin equipos de proceso."
            }
            Preset::All => "Todos los módulos.",
        }
    }

    pub fn modules(self) -> ModuleSet {
        use ModuleId as M;
        let basic = [M::Equipment, M::Process, M::Simulation];
        let full = [
            M::Sensors,
            M::Alarms,
            M::Electrical,
            M::Materials,
            M::History,
            M::Formulas,
        ];
        let pick: Vec<ModuleId> = match self {
            Preset::Basic => basic.to_vec(),
            Preset::FullProcess => [&basic[..], &full[..]].concat(),
            Preset::Manufacturing => [
                &basic[..],
                &full[..],
                &[M::Manufacturing, M::Costs, M::Packaging, M::Experiments],
            ]
            .concat(),
            Preset::Services => vec![
                M::Process,
                M::Simulation,
                M::Experiments,
                M::History,
                M::Formulas,
                M::Costs,
            ],
            Preset::All => ModuleId::all().collect(),
        };
        closure(&pick.into_iter().collect())
    }
}

/// Los módulos que un proyecto realmente usa, para migrar los de antes de los módulos. La
/// simulación y el historial siempre: todo proyecto se podía correr y grabar.
pub fn detect(p: &Project) -> ModuleSet {
    use ModuleId as M;
    let c = &p.costs;
    let m = &p.manufacturing;
    let uses = [
        (
            M::Process,
            !p.sequences.is_empty() || !p.stage_defs.is_empty(),
        ),
        (M::Equipment, !p.equipment.is_empty()),
        (M::Sensors, !p.sensors.is_empty()),
        (
            M::Alarms,
            !p.interlocks.is_empty() || p.sensors.iter().any(|s| !s.alarms.is_empty()),
        ),
        (
            M::Electrical,
            !(p.electrical.supplies.is_empty()
                && p.electrical.boards.is_empty()
                && p.electrical.circuits.is_empty()),
        ),
        (
            M::Materials,
            !p.inventory.materials.is_empty() || !p.recipes.is_empty() || !p.batches.is_empty(),
        ),
        (M::Simulation, true),
        (M::History, true),
        (M::Experiments, !p.experiments.list.is_empty()),
        (
            M::Formulas,
            !(p.formulas.variables.is_empty() && p.formulas.sheets.is_empty()),
        ),
        (
            M::Costs,
            !(c.resources.is_empty()
                && c.labor.is_empty()
                && c.services.is_empty()
                && c.overheads.is_empty()
                && c.materials.is_empty()),
        ),
        (
            M::Manufacturing,
            !(m.failures.is_empty()
                && m.plans.is_empty()
                && m.calendars.is_empty()
                && m.cycles.is_empty()),
        ),
        (M::Packaging, !p.packaging.stations.is_empty()),
        (
            M::Supply,
            !(p.supply.policies.is_empty() && p.supply.demand.is_empty()),
        ),
        (M::Transport, !p.transport.nodes.is_empty()),
    ];
    closure(&uses.into_iter().filter(|u| u.1).map(|u| u.0).collect())
}

#[cfg(test)]
mod tests;
