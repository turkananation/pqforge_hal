//! Simulated Caravel-style backend.

pub mod engine;
pub mod registers;

pub use engine::{SimAccelerator, SimTransport};
pub use registers::SimRegisters;
