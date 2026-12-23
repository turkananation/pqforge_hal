//! C ABI data types and Rust conversions.

use pqforge_hal_core::accelerator::Capabilities;
use pqforge_hal_core::descriptor::{COMPLETION_WORDS, Completion, DESCRIPTOR_WORDS, Descriptor};
use pqforge_hal_regs::Result;
use pqforge_hal_regs::regs::{
    ABI_VERSION, DESCRIPTOR_SLOT_BYTES, OTP_BYTES, SE_DOMAIN_COUNT, SE_STATUS_PRESENT,
    SE_STATUS_READY, SE_STATUS_ROLLBACK_LATCHED,
};

/// ABI version implemented by this library.
pub const PQFORGE_ABI_VERSION: u32 = 1;

/// Number of 32-bit words in the OTP/eFuse array.
pub const PQFORGE_OTP_WORDS: u32 = 512;

/// Number of secure-element counter domains; valid domains are below it.
pub const PQFORGE_SE_DOMAIN_COUNT: u8 = 5;

/// `pqforge_se_status` bit: the secure element is present.
pub const PQFORGE_SE_STATUS_PRESENT: u8 = 1 << 0;
/// `pqforge_se_status` bit: the secure element is ready.
pub const PQFORGE_SE_STATUS_READY: u8 = 1 << 1;
/// `pqforge_se_status` bit: a rollback was detected; the SE is latched.
pub const PQFORGE_SE_STATUS_ROLLBACK_LATCHED: u8 = 1 << 2;

/// Opaque accelerator handle.
///
/// Zero is never valid. Handles embed a generation counter, so a handle from a
/// destroyed accelerator is rejected even after its slot is reused.
pub type PqforgeAccelerator = u64;

/// Accelerator status values reported through the C ABI.
pub const PQFORGE_ACCELERATOR_READY: u8 = 0;
/// A descriptor is in flight.
pub const PQFORGE_ACCELERATOR_BUSY: u8 = 1;
/// A fault is latched.
pub const PQFORGE_ACCELERATOR_FAULTED: u8 = 2;
/// The accelerator is offline.
pub const PQFORGE_ACCELERATOR_OFFLINE: u8 = 3;

/// C mirror of the validated descriptor.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PqforgeDescriptor {
    /// Caller-assigned sequence number.
    pub sequence: u32,
    /// Operation selector.
    pub opcode: u16,
    /// Request flags.
    pub flags: u16,
    /// Input length in bytes.
    pub input_len: u32,
    /// Output length in bytes.
    pub output_len: u32,
    /// Shared-I/O input offset.
    pub input_addr: u32,
    /// Shared-I/O output offset.
    pub output_addr: u32,
    /// Key-vault handle, or zero.
    pub key_handle: u32,
    /// Reserved; must be zero.
    pub reserved: u32,
}

impl PqforgeDescriptor {
    /// Encodes the C fields as descriptor words.
    pub const fn to_words(self) -> [u32; DESCRIPTOR_WORDS] {
        [
            self.sequence,
            (self.opcode as u32) | ((self.flags as u32) << 16),
            self.input_len,
            self.output_len,
            self.input_addr,
            self.output_addr,
            self.key_handle,
            self.reserved,
        ]
    }

    /// Validates the C fields as a Rust descriptor.
    pub const fn to_descriptor(self) -> Result<Descriptor> {
        Descriptor::from_words(self.to_words())
    }

    /// Mirrors a validated Rust descriptor into C fields.
    pub const fn from_descriptor(descriptor: &Descriptor) -> Self {
        let [
            sequence,
            opcode_flags,
            input_len,
            output_len,
            input_addr,
            output_addr,
            key_handle,
            reserved,
        ] = descriptor.to_words();
        Self {
            sequence,
            opcode: (opcode_flags & 0xFFFF) as u16,
            flags: (opcode_flags >> 16) as u16,
            input_len,
            output_len,
            input_addr,
            output_addr,
            key_handle,
            reserved,
        }
    }
}

/// C mirror of the validated completion.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PqforgeCompletion {
    /// Sequence number echoed from the descriptor.
    pub sequence: u32,
    /// Stable status code; zero means success.
    pub status: i32,
    /// Produced output length in bytes.
    pub output_len: u32,
    /// Reserved; must be zero.
    pub reserved: u32,
}

impl PqforgeCompletion {
    /// Mirrors a validated Rust completion into C fields.
    pub const fn from_completion(completion: &Completion) -> Self {
        let [sequence, status, output_len, reserved] = completion.to_words();
        Self {
            sequence,
            status: status as i32,
            output_len,
            reserved,
        }
    }

    /// Validates the C fields as a Rust completion.
    pub const fn to_completion(self) -> Result<Completion> {
        Completion::from_words([
            self.sequence,
            self.status as u32,
            self.output_len,
            self.reserved,
        ])
    }
}

/// C mirror of the validated capability description.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PqforgeCapabilities {
    /// Accelerator ABI version.
    pub abi_version: u16,
    /// Supported algorithm-family bit mask.
    pub family_mask: u16,
    /// Maximum input length in bytes.
    pub max_input_bytes: u32,
    /// Maximum output length in bytes.
    pub max_output_bytes: u32,
    /// Descriptor ring depth.
    pub ring_depth: u16,
    /// Reserved; always zero.
    pub reserved: u16,
}

impl PqforgeCapabilities {
    /// Mirrors validated Rust capabilities into C fields.
    pub const fn from_capabilities(capabilities: &Capabilities) -> Self {
        Self {
            abi_version: capabilities.abi_version(),
            family_mask: capabilities.family_mask(),
            max_input_bytes: capabilities.max_input_bytes(),
            max_output_bytes: capabilities.max_output_bytes(),
            ring_depth: capabilities.ring_depth(),
            reserved: capabilities.reserved(),
        }
    }
}

const _: () = assert!(PQFORGE_ABI_VERSION == ABI_VERSION);
const _: () = assert!(core::mem::size_of::<PqforgeAccelerator>() == 8);

const _: () = assert!(OTP_BYTES.is_multiple_of(4));
const _: () = assert!(PQFORGE_OTP_WORDS == OTP_BYTES / 4);
const _: () = assert!(PQFORGE_SE_DOMAIN_COUNT as u32 == SE_DOMAIN_COUNT);
const _: () = assert!(PQFORGE_SE_STATUS_PRESENT == SE_STATUS_PRESENT as u8);
const _: () = assert!(PQFORGE_SE_STATUS_READY == SE_STATUS_READY as u8);
const _: () = assert!(PQFORGE_SE_STATUS_ROLLBACK_LATCHED == SE_STATUS_ROLLBACK_LATCHED as u8);

const _: () = assert!(core::mem::size_of::<PqforgeDescriptor>() == DESCRIPTOR_WORDS * 4);
const _: () = assert!(core::mem::size_of::<PqforgeDescriptor>() as u32 == DESCRIPTOR_SLOT_BYTES);
const _: () = assert!(core::mem::offset_of!(PqforgeDescriptor, opcode) == 4);
const _: () = assert!(core::mem::offset_of!(PqforgeDescriptor, input_len) == 8);
const _: () = assert!(core::mem::offset_of!(PqforgeDescriptor, key_handle) == 24);
const _: () = assert!(core::mem::offset_of!(PqforgeDescriptor, reserved) == 28);

const _: () = assert!(core::mem::size_of::<PqforgeCompletion>() == COMPLETION_WORDS * 4);
const _: () = assert!(core::mem::offset_of!(PqforgeCompletion, status) == 4);
const _: () = assert!(core::mem::offset_of!(PqforgeCompletion, reserved) == 12);

const _: () = assert!(core::mem::size_of::<PqforgeCapabilities>() == 16);
const _: () = assert!(core::mem::offset_of!(PqforgeCapabilities, max_input_bytes) == 4);
const _: () = assert!(core::mem::offset_of!(PqforgeCapabilities, ring_depth) == 12);
const _: () = assert!(core::mem::offset_of!(PqforgeCapabilities, reserved) == 14);

const _: () = assert!(
    PQFORGE_ACCELERATOR_READY == pqforge_hal_core::accelerator::AcceleratorStatus::Ready as u8
);
const _: () = assert!(
    PQFORGE_ACCELERATOR_BUSY == pqforge_hal_core::accelerator::AcceleratorStatus::Busy as u8
);
const _: () = assert!(
    PQFORGE_ACCELERATOR_FAULTED == pqforge_hal_core::accelerator::AcceleratorStatus::Faulted as u8
);
const _: () = assert!(
    PQFORGE_ACCELERATOR_OFFLINE == pqforge_hal_core::accelerator::AcceleratorStatus::Offline as u8
);
