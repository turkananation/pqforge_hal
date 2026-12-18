//! Error contract for the MMIO boundary.
//!
//! The HAL uses one stable status-code type across every crate so the same
//! value can cross the C ABI unchanged.

pub use pqforge_hal_regs::{Error, ErrorCode, Result};
