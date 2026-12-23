//! C ABI for the PQForge accelerator HAL with generation-checked handles.
//!
//! The `unsafe` operations are confined to `ffi.rs`; every block documents its
//! pointer contract and performs one operation. Handles are opaque 64-bit
//! values that embed a generation counter, so stale handles are rejected.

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

pub mod error;
pub mod ffi;
pub mod handle;
pub mod types;

pub use error::{
    PQFORGE_INTERNAL, PQFORGE_INVALID_ARGUMENT, PQFORGE_INVALID_STATE, PQFORGE_LENGTH_MISMATCH,
    PQFORGE_OK, PQFORGE_OUT_OF_RANGE, PQFORGE_OVERFLOW, PQFORGE_UNSUPPORTED, PqforgeError,
};
pub use types::{
    PQFORGE_ABI_VERSION, PQFORGE_ACCELERATOR_BUSY, PQFORGE_ACCELERATOR_FAULTED,
    PQFORGE_ACCELERATOR_OFFLINE, PQFORGE_ACCELERATOR_READY, PQFORGE_OTP_WORDS,
    PQFORGE_SE_DOMAIN_COUNT, PQFORGE_SE_STATUS_PRESENT, PQFORGE_SE_STATUS_READY,
    PQFORGE_SE_STATUS_ROLLBACK_LATCHED, PqforgeAccelerator, PqforgeCapabilities, PqforgeCompletion,
    PqforgeDescriptor,
};
