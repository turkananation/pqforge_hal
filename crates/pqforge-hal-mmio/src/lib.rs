//! Volatile memory-mapped I/O boundary for the PQForge accelerator.
//!
//! This is the only crate in which device pointers are dereferenced. The
//! `unsafe` operations are confined to the boundary modules `pointer`, `read`,
//! `write`, and `zeroize`; every block carries a `// SAFETY:` justification and
//! performs a single unsafe operation. Offsets are validated against the
//! region length before any pointer arithmetic.

#![no_std]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    clippy::indexing_slicing,
    clippy::undocumented_unsafe_blocks,
    clippy::multiple_unsafe_ops_per_block
)]

#[cfg(test)]
extern crate std;

pub mod error;
pub mod pointer;
pub mod read;
pub mod write;
pub mod zeroize;

#[cfg(test)]
mod tests;

pub use error::{Error, ErrorCode, Result};
pub use pointer::MmioRegion;
