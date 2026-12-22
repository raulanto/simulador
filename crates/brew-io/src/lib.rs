//! Una sola interfaz para el modo Prueba y el modo Real.

mod error;
pub mod experiment;
mod link;
mod real;
mod receiver;
mod sample;
mod sim;
mod traits;
pub mod wire;

pub use error::IoError;
pub use link::Link;
pub use real::RealDriver;
pub use receiver::{Receiver, Track};
pub use sample::Sample;
pub use sim::SimDriver;
pub use traits::{ActuatorSink, SignalSource};
