//! Una sola interfaz para el modo Prueba y el modo Real.

mod error;
mod real;
mod sim;
mod traits;

pub use error::IoError;
pub use real::RealDriver;
pub use sim::SimDriver;
pub use traits::{ActuatorSink, SignalSource};
