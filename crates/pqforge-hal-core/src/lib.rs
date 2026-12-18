//! Accelerator control, descriptor ring, fault handling, and hybrid failover.
//!
//! This is a `no_std`, allocation-free logic crate with no `unsafe` code. It
//! owns the transport-agnostic accelerator contract, the fixed-capacity SPSC
//! descriptor ring, the sticky fault latch, and the deterministic
//! hardware-to-software failover state machine. Secrets use `zeroize` and
//! constant-time comparison.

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

pub mod accelerator;
pub mod descriptor;
pub mod error;
pub mod failover;
pub mod fault;
pub mod policy;
pub mod ring;
pub mod secret;

#[cfg(test)]
mod tests;

#[cfg(kani)]
#[path = "../../../kani/descriptor_ring.rs"]
mod kani_descriptor_ring;

#[cfg(kani)]
#[path = "../../../kani/failover_policy.rs"]
mod kani_failover_policy;

pub use accelerator::{
    AcceleratorStatus, Capabilities, FAMILY_ALL, FAMILY_FN_DSA, FAMILY_LMS_XMSS, FAMILY_ML_DSA,
    FAMILY_ML_KEM, FAMILY_SLH_DSA, PqcAccelerator,
};
pub use descriptor::{
    ADDRESS_ALIGNMENT, COMPLETION_BYTES, COMPLETION_WORDS, Completion, DESCRIPTOR_BYTES,
    DESCRIPTOR_WORDS, Descriptor, FLAG_IRQ, FLAG_KNOWN_MASK, FLAG_LAST, IoRange, MAX_INPUT_BYTES,
    MAX_OUTPUT_BYTES, Opcode,
};
pub use error::{Error, ErrorCode, Result};
pub use failover::{FailoverAction, FailoverEvent, FailoverMachine, FailoverState};
pub use fault::{FaultKind, FaultSeverity, FaultStatus};
pub use policy::{FailoverPolicy, ZeroizePolicy};
pub use ring::DescriptorRing;
pub use secret::SecretBytes;
