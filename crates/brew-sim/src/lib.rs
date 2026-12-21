//! Motor de simulación determinista: paso fijo, semilla explícita y sin reloj de pared.

mod engine;
mod flow;
mod process;
mod sensors;
mod speed;
mod vessel;

pub use engine::{DEFAULT_DT_S, PipeState, Simulation};
pub use process::co2_equilibrium;
pub use sensors::Probe;
pub use speed::Speed;
pub use vessel::{AMBIENT_C, Liquid, Vessel};
