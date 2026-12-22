//! Manufactura (ADR 0012): fallas aleatorias con MTBF y MTTR sembrados, mantenimiento
//! preventivo y correctivo con técnicos, calendarios de turnos, tiempo muerto por causa y OEE.
//! La marcha está en `plant/manufacturing.rs`.

mod calendar;
mod check;
mod downtime;
mod life;
mod oee;
mod runtime;
mod settings;

pub use calendar::{Calendar, Clock, Shift, Span, WEEKDAYS, clock};
pub use check::problems;
pub use downtime::{Cause, Downtime, ParetoRow, pareto};
pub use life::{Life, gamma};
pub use oee::{LOSSES, Oee};
pub(crate) use runtime::Job;
pub use runtime::{Machine, Mark, Order, OrderState, Repair, Runtime, Times};
pub use settings::{Basis, FailureModel, IdealCycle, Manufacturing, PmPlan, Trigger};
