//! Ubicaciones en la planta: dónde se recibe, traspasos con capacidad y cuarentena, y el
//! traslado automático de un lote rechazado al almacén de cuarentena.

use super::inventory::Entry;
use super::{Change, Plant};
use crate::command::CommandError;
use crate::event::{EventKind, MaterialEvent};
use crate::id::ElementId;
use crate::materials::{LotStatus, MaterialError, MovementKind, WarehouseKind};

impl Plant {
    /// La ubicación de una recepción: la que se escribió (id, código o nombre) o la de
    /// recepción por defecto. Sin almacenes en el proyecto se acepta texto libre.
    pub(super) fn receiving_location(
        &self,
        text: &str,
        material: &ElementId,
    ) -> Result<String, MaterialError> {
        let inv = &self.project.inventory;
        if inv.warehouses.is_empty() {
            let t = text.trim();
            return Ok(if t.is_empty() { "Recepción" } else { t }.into());
        }
        let class_store = inv
            .class_of(material)
            .and_then(|c| c.warehouse.as_ref())
            .and_then(|w| inv.warehouses.iter().find(|x| &x.id == w))
            .and_then(|w| w.locations.first());
        let found = if text.trim().is_empty() {
            class_store.or_else(|| inv.default_location(&self.project.settings.store.warehouse))
        } else {
            inv.find_location(text).map(|(_, l)| l)
        };
        found
            .map(|l| l.id.0.clone())
            .ok_or_else(|| MaterialError::UnknownLocation(text.trim().into()))
    }

    /// Código del lote interno con el formato del proyecto; si ya existe, el número siguiente.
    pub(super) fn next_lot_code(&self, material: &ElementId, place: &str) -> ElementId {
        let p = &self.project;
        let inv = &p.inventory;
        let code = inv.material(material).map_or("", |m| m.code.as_str());
        let store = inv
            .locations()
            .find(|(_, l)| l.id.0 == place)
            .map_or("", |(w, _)| w.code.as_str());
        let mut n = inv.lots.len() as u32 + 1;
        loop {
            let id = ElementId::new(p.settings.lot_code(n, self.today(), code, store));
            if inv.lot(&id).is_none() {
                return id;
            }
            n += 1;
        }
    }

    /// Que en `to` quepa `quantity` más de lo que ya tiene.
    fn fits(&self, to: &ElementId, quantity: f64) -> Result<(), MaterialError> {
        let inv = &self.project.inventory;
        let Some((_, l)) = inv.locations().find(|(_, l)| &l.id == to) else {
            return Ok(());
        };
        let used: f64 = inv.stock_at(to).iter().map(|(_, q)| q).sum();
        match l.capacity {
            Some(c) if used + quantity > c + 1e-9 => Err(MaterialError::Rule(format!(
                "{} no tiene lugar: hay {used:.3} de {c:.3}",
                l.code
            ))),
            _ => Ok(()),
        }
    }

    /// Que la ubicación cumpla la temperatura de almacenamiento de la clase del material.
    pub(super) fn check_storage(
        &self,
        material: &ElementId,
        place: &str,
    ) -> Result<(), MaterialError> {
        let inv = &self.project.inventory;
        let (Some(c), Some((_, l))) = (
            inv.class_of(material),
            inv.locations().find(|(_, l)| l.id.0 == place),
        ) else {
            return Ok(());
        };
        if c.fits(l.min_c, l.max_c) {
            return Ok(());
        }
        let range = |a: Option<f64>, b: Option<f64>| {
            let t = |v: Option<f64>| v.map_or("…".to_string(), |x| format!("{x}"));
            format!("{} a {} °C", t(a), t(b))
        };
        Err(MaterialError::Rule(format!(
            "{} no sirve para {}: la clase pide {} y la ubicación está a {}",
            l.code,
            c.name,
            range(c.min_c, c.max_c),
            range(l.min_c, l.max_c)
        )))
    }

    pub(super) fn check_receipt_fits(&self, location: &str, q: f64) -> Result<(), MaterialError> {
        self.fits(&ElementId::new(location), q)
    }

    pub(super) fn transfer(
        &mut self,
        lot_id: &ElementId,
        to: &str,
        reason: &str,
    ) -> Result<Change, CommandError> {
        let inv = &self.project.inventory;
        let lot = inv
            .lot(lot_id)
            .ok_or_else(|| MaterialError::UnknownLot(lot_id.clone()))?;
        let (w, l) = inv
            .find_location(to)
            .ok_or_else(|| MaterialError::UnknownLocation(to.trim().into()))?;
        let to_id = l.id.clone();
        let from = inv.location_of(lot_id).unwrap_or_default();
        if from == to_id {
            return Err(MaterialError::Rule(format!("{lot_id} ya está en {}", l.code)).into());
        }
        if lot.status == LotStatus::Rejected && w.kind != WarehouseKind::Quarantine {
            return Err(MaterialError::Rule(format!(
                "{lot_id} está rechazado: solo va a un almacén de cuarentena"
            ))
            .into());
        }
        let quantity = inv.on_hand(lot_id);
        self.fits(&to_id, quantity)?;
        self.check_storage(&lot.material_id.clone(), &to_id.0)?;
        self.record_to(
            Entry {
                kind: MovementKind::Transfer,
                lot: lot_id,
                quantity,
                batch: None,
                stage: None,
                reason,
            },
            Some(to_id.clone()),
        );
        Ok((
            lot_id.clone(),
            EventKind::Material(MaterialEvent::Transferred {
                from: from.0,
                to: to_id.0,
            }),
        ))
    }

    /// Un lote rechazado pasa solo a la primera ubicación de cuarentena, si la hay.
    pub(super) fn quarantine_rejected(&mut self, lot: &ElementId) {
        let inv = &self.project.inventory;
        let Some(to) = inv
            .warehouses
            .iter()
            .filter(|w| w.kind == WarehouseKind::Quarantine)
            .find_map(|w| w.locations.first())
            .map(|l| l.id.clone())
        else {
            return;
        };
        if inv.location_of(lot).as_ref() != Some(&to) {
            let _ = self.transfer(lot, &to.0, "rechazado en la inspección");
        }
    }
}
