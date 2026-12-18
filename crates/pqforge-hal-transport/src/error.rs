//! Error contract for the transport layer.

pub use pqforge_hal_regs::{Error, ErrorCode, Result};

/// Converts an I/O error into a HAL error with an opaque detail value.
///
/// The detail carries the platform error number when one exists; it is
/// diagnostic data, not a stable status.
pub fn from_io(error: &std::io::Error) -> Error {
    let detail = match error.raw_os_error() {
        Some(code) => code as u32,
        None => 0,
    };
    Error::internal(detail)
}
