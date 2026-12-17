//! Lecturas de sensores ya calibradas, en la unidad del SI de cada sensor.

use std::collections::BTreeMap;

use crate::id::ElementId;

pub type Readings = BTreeMap<ElementId, f64>;
