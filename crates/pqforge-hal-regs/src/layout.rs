//! Memory-map layout for the PQForge accelerator.
//!
//! The accelerator exposes a 64 KiB address window. Every window is 4 KiB
//! aligned, and the `#[repr(C)]` block types below have compile-time size and
//! offset assertions so the Rust layout, the C header, and the RTL register
//! map cannot drift silently.

use crate::error::{Error, Result};

/// Base address of the accelerator window.
pub const ACCELERATOR_BASE: u32 = 0x3000_0000;
/// Total size of the accelerator window in bytes.
pub const ACCELERATOR_WINDOW_BYTES: u32 = 64 * 1024;

/// CSR window offset.
pub const CSR_WINDOW_OFFSET: u32 = 0x0000;
/// CSR window size.
pub const CSR_WINDOW_BYTES: u32 = 4 * 1024;
/// Mailbox window offset.
pub const MAILBOX_WINDOW_OFFSET: u32 = 0x1000;
/// Mailbox window size.
pub const MAILBOX_WINDOW_BYTES: u32 = 4 * 1024;
/// Instruction RAM window offset.
pub const INSTRUCTION_WINDOW_OFFSET: u32 = 0x2000;
/// Instruction RAM window size.
pub const INSTRUCTION_WINDOW_BYTES: u32 = 16 * 1024;
/// Shared I/O window offset.
pub const SHARED_IO_WINDOW_OFFSET: u32 = 0x6000;
/// Shared I/O window size.
pub const SHARED_IO_WINDOW_BYTES: u32 = 32 * 1024;
/// Key vault window offset.
pub const KEY_VAULT_WINDOW_OFFSET: u32 = 0xE000;
/// Key vault window size.
pub const KEY_VAULT_WINDOW_BYTES: u32 = 4 * 1024;
/// Reserved window offset.
pub const RESERVED_WINDOW_OFFSET: u32 = 0xF000;
/// Reserved window size.
pub const RESERVED_WINDOW_BYTES: u32 = 4 * 1024;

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
/// Reserved window.
pub const RESERVED: Window = Window::new(RESERVED_WINDOW_OFFSET, RESERVED_WINDOW_BYTES);

/// Every mapped window in ascending offset order.
pub const WINDOWS: [Window; 6] = [CSR, MAILBOX, INSTRUCTION, SHARED_IO, KEY_VAULT, RESERVED];

/// Control, status, interrupt, and error registers.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CsrBlock {
    /// Control register.
    pub ctrl: u32,
    /// Status register.
    pub status: u32,
    /// Interrupt-pending register.
    pub irq: u32,
    /// Interrupt-enable register.
    pub irq_enable: u32,
    /// Command register.
    pub command: u32,
    /// Last error code.
    pub error: u32,
    /// Command sequence number.
    pub sequence: u32,
    /// Descriptor ring base address.
    pub descriptor_addr: u32,
    /// Completion ring base address.
    pub completion_addr: u32,
    /// Reserved for future control registers.
    pub reserved_0: [u8; 0xD8],
    /// Version register.
    pub version: u32,
    /// Reserved to the window boundary.
    pub reserved_1: [u8; 0xF00],
}

/// Host/device mailbox registers.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MailboxBlock {
    /// Host-to-device command FIFO.
    pub command: u32,
    /// Device-to-host response FIFO.
    pub response: u32,
    /// Mailbox status.
    pub status: u32,
    /// Mailbox FIFO depth.
    pub depth: u32,
    /// Reserved to the window boundary.
    pub reserved: [u8; 0xFF0],
}

/// One 16-byte microcode instruction.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Instruction {
    /// Operation selector.
    pub opcode: u32,
    /// First operand.
    pub operand_a: u32,
    /// Second operand.
    pub operand_b: u32,
    /// Instruction flags.
    pub flags: u32,
}

/// Instruction RAM contents.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct InstructionRam {
    /// Microcode instructions.
    pub entries: [Instruction; 1024],
}

/// Host-visible shared input/output registers.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SharedIoBlock {
    /// Shared data register.
    pub data: u32,
    /// Transfer length.
    pub length: u32,
    /// Shared I/O status.
    pub status: u32,
    /// Capacity in bytes.
    pub capacity: u32,
    /// Reserved to the window boundary.
    pub reserved: [u8; 0x7FF0],
}

/// Write-only key vault registers.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KeyVaultBlock {
    /// Key material.
    pub data: u32,
    /// Key slot index.
    pub index: u32,
    /// Commit strobe.
    pub commit: u32,
    /// Key vault status.
    pub status: u32,
    /// Hardware zeroize strobe.
    pub zeroize: u32,
    /// Reserved to the window boundary.
    pub reserved: [u8; 0xFEC],
}

/// Reserved bring-up and test registers.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ReservedBlock {
    /// Scratch register.
    pub scratch: u32,
    /// Window magic value.
    pub magic: u32,
    /// Reserved to the window boundary.
    pub reserved: [u8; 0xFF8],
}

const _: () = assert!(core::mem::size_of::<CsrBlock>() == CSR_WINDOW_BYTES as usize);
const _: () =
    assert!(core::mem::offset_of!(CsrBlock, version) == crate::regs::CSR_VERSION as usize);
const _: () = assert!(core::mem::size_of::<MailboxBlock>() == MAILBOX_WINDOW_BYTES as usize);
const _: () = assert!(
    core::mem::offset_of!(MailboxBlock, response) == crate::regs::MAILBOX_RESPONSE as usize
);
const _: () = assert!(core::mem::size_of::<InstructionRam>() == INSTRUCTION_WINDOW_BYTES as usize);
const _: () = assert!(core::mem::size_of::<SharedIoBlock>() == SHARED_IO_WINDOW_BYTES as usize);
const _: () = assert!(
    core::mem::offset_of!(SharedIoBlock, capacity) == crate::regs::SHARED_IO_CAPACITY as usize
);
const _: () = assert!(core::mem::size_of::<KeyVaultBlock>() == KEY_VAULT_WINDOW_BYTES as usize);
const _: () = assert!(
    core::mem::offset_of!(KeyVaultBlock, zeroize) == crate::regs::KEY_VAULT_ZEROIZE as usize
);
const _: () = assert!(core::mem::size_of::<ReservedBlock>() == RESERVED_WINDOW_BYTES as usize);
const _: () =
    assert!(core::mem::size_of::<Instruction>() == crate::regs::INSTRUCTION_BYTES as usize);
