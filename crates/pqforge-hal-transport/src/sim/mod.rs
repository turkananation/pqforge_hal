//! Simulated Caravel-style backend.

pub mod engine;
pub mod otp;
pub mod registers;
pub mod se;

pub use engine::{SimAccelerator, SimTransport};
pub use otp::SimOtp;
pub use registers::SimRegisters;
pub use se::SimSecureElement;
