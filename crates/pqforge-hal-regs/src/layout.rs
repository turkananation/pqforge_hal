//! Memory-map layout for the PQForge accelerator.
//!
//! The accelerator exposes a 64 KiB address window. Every window is 4 KiB
//! aligned, and the `#[repr(C)]` block types below have compile-time size and
//! offset assertions so the Rust layout, the C header, and the RTL register
//! map cannot drift silently.
//!
//! All numbers come from `register_schema.toml` through the generated
//! `generated` module. The block types are generated there as well;
//! this module keeps the [`Window`] abstraction and re-exports the blocks and
//! window constants so callers keep one import path.

use crate::error::{Error, Result};

pub use crate::generated::{
    ACCELERATOR_BASE, ACCELERATOR_WINDOW_BYTES, CSR_WINDOW_BYTES, CSR_WINDOW_OFFSET,
    INSTRUCTION_WINDOW_BYTES, INSTRUCTION_WINDOW_OFFSET, KEY_VAULT_WINDOW_BYTES,
    KEY_VAULT_WINDOW_OFFSET, MAILBOX_WINDOW_BYTES, MAILBOX_WINDOW_OFFSET, RESERVED_WINDOW_BYTES,
    RESERVED_WINDOW_OFFSET, SHARED_IO_WINDOW_BYTES, SHARED_IO_WINDOW_OFFSET, WINDOW_COUNT,
};
pub use crate::generated::{
    CompletionSlot, CsrBlock, DescriptorSlot, Instruction, InstructionRam, KeyVaultBlock,
    MailboxBlock, ReservedBlock, SharedIoBlock,
};

/// A named, aligned sub-window of the accelerator address space.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Window {
    offset: u32,
    size: u32,
}

impl Window {
    /// Creates a window descriptor.
    pub const fn new(offset: u32, size: u32) -> Self {
        Self { offset, size }
    }

    /// Returns the window offset from [`ACCELERATOR_BASE`].
    pub const fn offset(self) -> u32 {
        self.offset
    }

    /// Returns the window size in bytes.
    pub const fn size(self) -> u32 {
        self.size
    }

    /// Returns the exclusive end offset, or an overflow error.
    pub const fn end(self) -> Result<u32> {
        match self.offset.checked_add(self.size) {
            Some(end) => Ok(end),
            None => Err(Error::overflow(self.offset)),
        }
    }

    /// Returns `true` when `offset` lies inside the window.
    pub const fn contains(self, offset: u32) -> bool {
        offset < self.size
    }

    /// Resolves a register offset inside this window to an absolute address.
    pub const fn address(self, register_offset: u32) -> Result<u32> {
        if !self.contains(register_offset) {
            return Err(Error::out_of_range(register_offset));
        }
        match ACCELERATOR_BASE.checked_add(self.offset) {
            Some(window_base) => match window_base.checked_add(register_offset) {
                Some(address) => Ok(address),
                None => Err(Error::overflow(register_offset)),
            },
            None => Err(Error::overflow(self.offset)),
        }
    }
}

/// CSR window.
pub const CSR: Window = Window::new(CSR_WINDOW_OFFSET, CSR_WINDOW_BYTES);
/// Mailbox window.
pub const MAILBOX: Window = Window::new(MAILBOX_WINDOW_OFFSET, MAILBOX_WINDOW_BYTES);
/// Instruction RAM window.
pub const INSTRUCTION: Window = Window::new(INSTRUCTION_WINDOW_OFFSET, INSTRUCTION_WINDOW_BYTES);
/// Shared I/O window.
pub const SHARED_IO: Window = Window::new(SHARED_IO_WINDOW_OFFSET, SHARED_IO_WINDOW_BYTES);
/// Key vault window.
pub const KEY_VAULT: Window = Window::new(KEY_VAULT_WINDOW_OFFSET, KEY_VAULT_WINDOW_BYTES);
/// Reserved window: bring-up registers and the one-way OTP/eFuse array.
pub const RESERVED: Window = Window::new(RESERVED_WINDOW_OFFSET, RESERVED_WINDOW_BYTES);

/// Every mapped window in ascending offset order.
pub const WINDOWS: [Window; 6] = [CSR, MAILBOX, INSTRUCTION, SHARED_IO, KEY_VAULT, RESERVED];

const _: () = assert!(WINDOWS.len() == WINDOW_COUNT as usize);
// The secure-element register block ends before the OTP array begins.
const _: () = assert!(crate::regs::SE_ERROR + 4 <= crate::regs::OTP_OFFSET);
