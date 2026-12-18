//! Transport-agnostic accelerator contract.

use pqforge_hal_regs::regs::{ABI_VERSION, SHARED_IO_BYTES};
use pqforge_hal_regs::{Error, Result};

use crate::descriptor::{Completion, Descriptor, MAX_INPUT_BYTES, MAX_OUTPUT_BYTES};

/// Capability bit for ML-KEM operations.
pub const FAMILY_ML_KEM: u16 = 1 << 0;
/// Capability bit for ML-DSA operations.
pub const FAMILY_ML_DSA: u16 = 1 << 1;
/// Capability bit for SLH-DSA operations.
pub const FAMILY_SLH_DSA: u16 = 1 << 2;
/// Capability bit for LMS/XMSS operations.
pub const FAMILY_LMS_XMSS: u16 = 1 << 3;
/// Capability bit for FN-DSA operations.
pub const FAMILY_FN_DSA: u16 = 1 << 4;
/// Every capability bit defined by ABI version 1.
pub const FAMILY_ALL: u16 =
    FAMILY_ML_KEM | FAMILY_ML_DSA | FAMILY_SLH_DSA | FAMILY_LMS_XMSS | FAMILY_FN_DSA;

const DETAIL_ABI: u32 = 0x0401;
const DETAIL_FAMILY: u32 = 0x0402;
const DETAIL_LIMITS: u32 = 0x0403;
const DETAIL_RING_DEPTH: u32 = 0x0404;

/// Operational state reported by an accelerator.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AcceleratorStatus {
    /// The accelerator accepts descriptors.
    Ready = 0,
    /// A descriptor is in flight.
    Busy = 1,
    /// A fault is latched.
    Faulted = 2,
    /// The accelerator is unavailable; software fallback is required.
    Offline = 3,
}

/// A validated description of accelerator capabilities.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Capabilities {
    abi_version: u16,
    family_mask: u16,
    max_input_bytes: u32,
    max_output_bytes: u32,
    ring_depth: u16,
    reserved: u16,
}

impl Capabilities {
    /// Creates and validates a capability description.
    pub const fn new(
        abi_version: u16,
        family_mask: u16,
        max_input_bytes: u32,
        max_output_bytes: u32,
        ring_depth: u16,
    ) -> Result<Self> {
        if abi_version != ABI_VERSION as u16 {
            return Err(Error::unsupported(DETAIL_ABI));
        }
        if family_mask == 0 || family_mask & !FAMILY_ALL != 0 {
            return Err(Error::invalid_argument(DETAIL_FAMILY));
        }
        if max_input_bytes == 0
            || max_input_bytes > MAX_INPUT_BYTES
            || max_input_bytes > SHARED_IO_BYTES
            || max_output_bytes == 0
            || max_output_bytes > MAX_OUTPUT_BYTES
            || max_output_bytes > SHARED_IO_BYTES
        {
            return Err(Error::out_of_range(DETAIL_LIMITS));
        }
        if ring_depth == 0 {
            return Err(Error::invalid_argument(DETAIL_RING_DEPTH));
        }
        Ok(Self {
            abi_version,
            family_mask,
            max_input_bytes,
            max_output_bytes,
            ring_depth,
            reserved: 0,
        })
    }

    /// Returns the accelerator ABI version.
    pub const fn abi_version(&self) -> u16 {
        self.abi_version
    }

    /// Returns the supported algorithm-family bit mask.
    pub const fn family_mask(&self) -> u16 {
        self.family_mask
    }

    /// Returns the maximum input length in bytes.
    pub const fn max_input_bytes(&self) -> u32 {
        self.max_input_bytes
    }

    /// Returns the maximum output length in bytes.
    pub const fn max_output_bytes(&self) -> u32 {
        self.max_output_bytes
    }

    /// Returns the descriptor ring depth.
    pub const fn ring_depth(&self) -> u16 {
        self.ring_depth
    }

    /// Returns the reserved word, always zero for validated values.
    pub const fn reserved(&self) -> u16 {
        self.reserved
    }
}

/// Common contract implemented by every accelerator backend.
///
/// Implementations must validate descriptors, return typed errors instead of
/// panicking, and zeroize key material on [`PqcAccelerator::zeroize`].
pub trait PqcAccelerator {
    /// Returns the capabilities of this backend.
    fn capabilities(&self) -> Capabilities;

    /// Returns the current operational state.
    fn status(&self) -> AcceleratorStatus;

    /// Submits one descriptor and waits for its completion.
    ///
    /// # Errors
    ///
    /// Returns a typed error when the descriptor is invalid, the accelerator is
    /// faulted or offline, or the operation is unsupported.
    fn submit(&mut self, descriptor: &Descriptor) -> Result<Completion>;

    /// Zeroizes key material held by the accelerator.
    ///
    /// # Errors
    ///
    /// Returns a typed error when the hardware zeroize strobe cannot be
    /// completed.
    fn zeroize(&mut self) -> Result<()>;
}

const _: () = assert!(core::mem::size_of::<Capabilities>() == 16);
const _: () = assert!(core::mem::offset_of!(Capabilities, reserved) == 14);
