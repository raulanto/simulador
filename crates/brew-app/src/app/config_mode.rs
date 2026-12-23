//! Resultados contra configuración (fase P2 de `docs/plan-pulido-interfaces.md`): las pestañas
//! de módulo tienen subpestañas «Resultados» y «Configurar», y las configuraciones largas, modo
//! simple y avanzado. Aquí solo hay lógica; se pinta en `views/result_tabs.rs`.

use std::collections::BTreeMap;

use brew_core::Project;
use brew_core::cost::CostSettings;
use brew_core::manufacturing::Manufacturing;
use brew_core::supply::Supply;

use super::guide::Facts;
use super::store_form::Sheet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sub {
    Results,
    Configure,
}

/// Si al módulo le falta lo mínimo para dar resultados (lo mismo que pide el aviso de P1).
pub fn needs_config(sheet: Sheet, f: &Facts) -> bool {
    match sheet {
        Sheet::Costs => !f.costs,
        Sheet::Maintenance => !f.maintenance,
        Sheet::Supply => !f.supply,
        // Sin red se dibuja en el plano; sin vehículos, aquí.
        Sheet::Transport => f.routes && !f.vehicles,
        Sheet::Packaging => !f.packaging,
        Sheet::Experiments => f.experiments == 0,
        _ => false,
    }
}

/// Lo elegido por pestaña en este proyecto; se guarda con el estado de la interfaz.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConfigUi {
    /// `Sheet::id` → `true` si la última elegida fue «Configurar».
    pub configure: BTreeMap<String, bool>,
    /// `Sheet::id` → modo avanzado.
    pub advanced: BTreeMap<String, bool>,
}

impl ConfigUi {
    /// La elegida antes; si nunca se eligió, «Configurar» si falta lo mínimo.
    pub fn current(&self, sheet: Sheet, f: &Facts) -> Sub {
        match self.configure.get(sheet.id()) {
            Some(true) => Sub::Configure,
            Some(false) => Sub::Results,
            None if needs_config(sheet, f) => Sub::Configure,
            None => Sub::Results,
        }
    }

    pub fn choose(&mut self, sheet: Sheet, sub: Sub) {
        self.configure
            .insert(sheet.id().to_string(), sub == Sub::Configure);
    }

    pub fn is_advanced(&self, sheet: Sheet) -> bool {
        self.advanced.get(sheet.id()).copied().unwrap_or(false)
    }

    pub fn set_advanced(&mut self, sheet: Sheet, on: bool) {
        self.advanced.insert(sheet.id().to_string(), on);
    }
}

/// Una sección de una configuración larga: su nivel, su frase y si tiene algo distinto de lo
/// predeterminado (para avisarlo en modo simple).
pub trait Part: Copy + PartialEq + 'static {
    const ALL: &'static [Self];
    fn advanced(self) -> bool;
    fn help(self) -> &'static str;
    fn active(self, p: &Project) -> bool;
}

/// Las secciones que se ven en un modo, en su orden; con `first`, esa va primero (la que pide
/// el aviso de lo que falta).
pub fn shown<T: Part>(advanced: bool, first: Option<T>) -> Vec<T> {
    let mut v: Vec<T> = T::ALL
        .iter()
        .copied()
        .filter(|s| advanced || !s.advanced())
        .collect();
    if let Some(f) = first
        && let Some(ix) = v.iter().position(|s| *s == f)
    {
        let s = v.remove(ix);
        v.insert(0, s);
    }
    v
}

/// Las secciones avanzadas con algo escrito: el modo simple las nombra.
pub fn active_advanced<T: Part>(p: &Project) -> Vec<T> {
    T::ALL
        .iter()
        .copied()
        .filter(|s| s.advanced() && s.active(p))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostPart {
    Currency,
    Energy,
    Labor,
    Resources,
    Materials,
    Services,
    Overheads,
    Others,
}

impl Part for CostPart {
    const ALL: &'static [Self] = &[
        Self::Currency,
        Self::Energy,
        Self::Labor,
        Self::Resources,
        Self::Materials,
        Self::Services,
        Self::Overheads,
        Self::Others,
    ];

    fn advanced(self) -> bool {
        matches!(
            self,
            Self::Materials | Self::Services | Self::Overheads | Self::Others
        )
    }

    fn help(self) -> &'static str {
        match self {
            Self::Currency => "La moneda en que se muestran todos los costos.",
            Self::Energy => "Precio de la electricidad por periodo y cargo por demanda.",
            Self::Labor => "Operadores y su costo por hora en turno.",
            Self::Resources => "Costo por hora de cada equipo ocupado, ocioso o por uso.",
            Self::Materials => "Costo estándar de los materiales que no traen precio de lote.",
            Self::Services => "Agua, gas y otros servicios por unidad usada.",
            Self::Overheads => "Indirectos fijos por hora, día, lote o corrida.",
            Self::Others => "Merma, espera y tiempo de entidades, y hora de técnico.",
        }
    }

    fn active(self, p: &Project) -> bool {
        let (c, d) = (&p.costs, CostSettings::default());
        match self {
            Self::Currency => c.currency != d.currency,
            Self::Energy => c.energy != d.energy,
            Self::Labor => !c.labor.is_empty(),
            Self::Resources => !c.resources.is_empty() || c.default_resource != d.default_resource,
            Self::Materials => !c.materials.is_empty(),
            Self::Services => !c.services.is_empty(),
            Self::Overheads => !c.overheads.is_empty(),
            Self::Others => {
                c.scrap_pct != d.scrap_pct
                    || c.wait_per_h != d.wait_per_h
                    || c.entity_per_h != d.entity_per_h
                    || c.technician_per_h != d.technician_per_h
                    || c.per_failure != d.per_failure
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaintenancePart {
    General,
    Failures,
    Plans,
    Calendars,
    Cycles,
}

impl Part for MaintenancePart {
    const ALL: &'static [Self] = &[
        Self::General,
        Self::Failures,
        Self::Plans,
        Self::Calendars,
        Self::Cycles,
    ];

    fn advanced(self) -> bool {
        matches!(self, Self::General | Self::Calendars | Self::Cycles)
    }

    fn help(self) -> &'static str {
        match self {
            Self::General => "Día y hora de inicio para los turnos, y cuántos técnicos hay.",
            Self::Failures => "Cada cuánto falla un equipo y cuánto tarda en repararse.",
            Self::Plans => "Mantenimiento preventivo por tiempo, uso o piezas.",
            Self::Calendars => "Turnos, descansos y festivos de equipos y personas.",
            Self::Cycles => "Tiempo ideal por pieza, para el rendimiento del OEE.",
        }
    }

    fn active(self, p: &Project) -> bool {
        let (m, d) = (&p.manufacturing, Manufacturing::default());
        match self {
            Self::General => m.clock != d.clock || m.technicians != d.technicians,
            Self::Failures => !m.failures.is_empty(),
            Self::Plans => !m.plans.is_empty(),
            Self::Calendars => !m.calendars.is_empty(),
            Self::Cycles => !m.cycles.is_empty(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupplyPart {
    General,
    Policies,
    Terms,
    Demand,
}

impl Part for SupplyPart {
    const ALL: &'static [Self] = &[Self::General, Self::Policies, Self::Terms, Self::Demand];

    fn advanced(self) -> bool {
        matches!(self, Self::General | Self::Demand)
    }

    fn help(self) -> &'static str {
        match self {
            Self::General => "Costo anual de mantener inventario, en % de su valor.",
            Self::Policies => "Cuándo y cuánto pedir de cada material.",
            Self::Terms => "Tiempo de entrega, mínimo, múltiplo y costo de cada proveedor.",
            Self::Demand => "Pedidos de clientes que salen del almacén.",
        }
    }

    fn active(self, p: &Project) -> bool {
        let s = &p.supply;
        match self {
            Self::General => s.holding_pct_year != Supply::default().holding_pct_year,
            Self::Policies => !s.policies.is_empty(),
            Self::Terms => !s.terms.is_empty(),
            Self::Demand => !s.demand.is_empty(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportPart {
    Nodes,
    Segments,
    Vehicles,
    Conveyors,
    Moves,
}

impl Part for TransportPart {
    const ALL: &'static [Self] = &[
        Self::Nodes,
        Self::Segments,
        Self::Vehicles,
        Self::Conveyors,
        Self::Moves,
    ];

    fn advanced(self) -> bool {
        matches!(self, Self::Conveyors | Self::Moves)
    }

    fn help(self) -> &'static str {
        match self {
            Self::Nodes => "Puntos de la red: almacén, andén, molienda, cargador.",
            Self::Segments => "Tramos entre puntos, con sentido, carril y velocidad.",
            Self::Vehicles => "Montacargas y AGV, con su capacidad y batería.",
            Self::Conveyors => "Bandas fijas entre dos puntos.",
            Self::Moves => "Qué se mueve solo: recepciones y producto terminado.",
        }
    }

    fn active(self, p: &Project) -> bool {
        let t = &p.transport;
        match self {
            Self::Nodes => !t.nodes.is_empty(),
            Self::Segments => !t.segments.is_empty(),
            Self::Vehicles => !t.vehicles.is_empty(),
            Self::Conveyors => !t.conveyors.is_empty(),
            Self::Moves => !t.moves.is_empty(),
        }
    }
}

/// La sección que pide el aviso de lo que falta, para abrirla primero.
pub fn missing_cost(f: &Facts) -> Option<CostPart> {
    (!f.costs).then_some(CostPart::Resources)
}

pub fn missing_maintenance(f: &Facts) -> Option<MaintenancePart> {
    (!f.maintenance).then_some(MaintenancePart::Failures)
}

pub fn missing_supply(f: &Facts) -> Option<SupplyPart> {
    (!f.supply).then_some(SupplyPart::Policies)
}

pub fn missing_transport(f: &Facts) -> Option<TransportPart> {
    match (f.routes, f.vehicles) {
        (false, _) => Some(TransportPart::Nodes),
        (true, false) => Some(TransportPart::Vehicles),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
