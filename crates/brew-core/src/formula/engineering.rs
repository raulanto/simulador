//! Fórmulas de ingeniería del motor, de solo lectura: las mismas de `piping::hydraulics` y
//! `electrical`, para revisar a mano lo que calcula la simulación.

use super::builtin::arity;
use super::error::{ErrorKind, FormulaError};
use super::value::Value;
use crate::piping::hydraulics::{
    Fluid, friction, joukowsky_pa, npsh_available_m, reynolds, vapor_pressure_pa, velocity,
};

/// Agua a 20 °C.
const WATER: Fluid = Fluid {
    density: 998.0,
    viscosity: 0.001,
};

fn arg(args: &[Value], i: usize, default: Option<f64>) -> Result<f64, FormulaError> {
    match (args.get(i), default) {
        (Some(Value::Empty) | None, Some(d)) => Ok(d),
        (Some(v), _) => v.as_num(),
        (None, None) => Err(FormulaError::new(ErrorKind::Value, "falta un argumento")),
    }
}

fn positive(v: f64, what: &str) -> Result<f64, FormulaError> {
    if v > 0.0 {
        Ok(v)
    } else {
        Err(FormulaError::new(
            ErrorKind::Num,
            format!("{what} debe ser mayor que cero"),
        ))
    }
}

/// `None` si `name` (canónico) no es de este módulo.
pub(super) fn call(name: &str, args: &[Value]) -> Option<Result<Value, FormulaError>> {
    let r = match name {
        "REYNOLDS" => arity(args, 2, 4).and_then(|()| {
            let f = Fluid {
                density: positive(arg(args, 2, Some(WATER.density))?, "la densidad")?,
                viscosity: positive(arg(args, 3, Some(WATER.viscosity))?, "la viscosidad")?,
            };
            Ok(reynolds(arg(args, 0, None)?, arg(args, 1, None)?, f))
        }),
        "DARCY" => arity(args, 3, 3).and_then(|()| {
            Ok(friction(
                arg(args, 0, None)?,
                arg(args, 1, None)?,
                positive(arg(args, 2, None)?, "el diámetro")?,
            ))
        }),
        "VELOCITY" => arity(args, 2, 2).and_then(|()| {
            Ok(velocity(
                arg(args, 0, None)?,
                positive(arg(args, 1, None)?, "el diámetro")?,
            ))
        }),
        "JOUKOWSKY" => arity(args, 3, 3).and_then(|()| {
            Ok(joukowsky_pa(
                arg(args, 0, None)?,
                arg(args, 1, None)?,
                arg(args, 2, None)?,
            ))
        }),
        "VAPOR_PRESSURE" => {
            arity(args, 1, 1).and_then(|()| Ok(vapor_pressure_pa(arg(args, 0, None)?)))
        }
        "NPSHA" => arity(args, 4, 5).and_then(|()| {
            let f = Fluid {
                density: positive(arg(args, 4, Some(1000.0))?, "la densidad")?,
                viscosity: WATER.viscosity,
            };
            Ok(npsh_available_m(
                arg(args, 0, None)?,
                arg(args, 1, None)?,
                arg(args, 2, None)?,
                arg(args, 3, None)?,
                f,
            ))
        }),
        "AMPACITY" => arity(args, 1, 2).and_then(|()| {
            let phases = arg(args, 1, Some(1.0))?;
            Ok(crate::electrical::ampacity_a(
                positive(arg(args, 0, None)?, "la sección")?,
                if phases >= 3.0 { 3 } else { 1 },
            ))
        }),
        _ => return None,
    };
    Some(r.map(Value::num))
}
