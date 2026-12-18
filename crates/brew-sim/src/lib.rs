//! Motor de simulación determinista: paso fijo, semilla explícita y sin reloj de pared.

mod engine;
mod flow;
mod sensors;
mod speed;
mod vessel;

pub use engine::{DEFAULT_DT_S, Simulation};
pub use speed::Speed;
pub use vessel::{AMBIENT_C, Vessel};
