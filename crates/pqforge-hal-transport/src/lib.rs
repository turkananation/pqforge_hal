//! Host-side transport framing and simulated accelerator backend.
//!
//! This crate is `std`-enabled and contains no `unsafe` code. It provides
//! CRC-32C framed request/response links for UART, SPI, and PCIe bridges, a
//! host client that sequences descriptors, and a deterministic simulated
//! Caravel-style register file and accelerator.

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    clippy::indexing_slicing
)]

pub mod crc32c;
pub mod error;
pub mod frame;
pub mod host;
pub mod pcie;
pub mod sim;
pub mod spi;
pub mod uart;

#[cfg(test)]
mod tests;

pub use error::{Error, ErrorCode, Result};
pub use frame::{Frame, FrameKind, MAX_PAYLOAD_BYTES};
pub use host::{HostClient, Transport};
