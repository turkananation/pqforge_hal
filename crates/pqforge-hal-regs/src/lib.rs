//! Safe register-layout contract for the PQForge accelerator.
//!
//! This crate contains no `unsafe` code, no allocation, and no panicking
//! operations on validated inputs. It is the single source of truth for the
//! memory map, register offsets, bit positions, and stable status codes.

#![no_std]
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

#[cfg(test)]
extern crate std;

mod generated;

pub mod bits;
pub mod error;
pub mod layout;
pub mod regs;

#[cfg(test)]
mod tests;

pub use error::{Error, ErrorCode, Result};
