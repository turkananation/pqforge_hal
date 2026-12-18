//! Register offsets and bit definitions for the PQForge accelerator.
//!
//! Offsets are relative to the start of their memory window. The window
//! origins are defined in [`crate::layout`].

/// ABI version reported by `CSR.VERSION` and the C header.
pub const ABI_VERSION: u32 = 1;

/// Hardware identifier expected in `CSR.VERSION` bits 31..16.
pub const HARDWARE_ID: u32 = 0x5046;

// ---------------------------------------------------------------------------
// CSR window (offset 0x0000, size 4 KiB)
// ---------------------------------------------------------------------------

/// Control register.
pub const CSR_CTRL: u32 = 0x000;
/// Status register.
pub const CSR_STATUS: u32 = 0x004;
/// Interrupt-pending register (write one to clear).
pub const CSR_IRQ: u32 = 0x008;
/// Interrupt-enable register.
pub const CSR_IRQ_ENABLE: u32 = 0x00C;
/// Command register.
pub const CSR_COMMAND: u32 = 0x010;
/// Last error code.
pub const CSR_ERROR: u32 = 0x014;
/// Command sequence number.
pub const CSR_SEQUENCE: u32 = 0x018;
/// Descriptor ring base address.
pub const CSR_DESCRIPTOR_ADDR: u32 = 0x01C;
/// Completion ring base address.
pub const CSR_COMPLETION_ADDR: u32 = 0x020;
/// Read-only version register: hardware ID in the upper half, ABI in the lower.
pub const CSR_VERSION: u32 = 0x0FC;

/// `CTRL.START`: begin processing descriptors.
pub const CTRL_START: u32 = 1 << 0;
/// `CTRL.RESET`: reset the datapath.
pub const CTRL_RESET: u32 = 1 << 1;
/// `CTRL.IRQ_ENABLE`: master interrupt enable.
pub const CTRL_IRQ_ENABLE: u32 = 1 << 2;
/// `CTRL.ZEROIZE`: request hardware zeroization of the key vault.
pub const CTRL_ZEROIZE: u32 = 1 << 3;

/// `STATUS.READY`: the accelerator accepts commands.
pub const STATUS_READY: u32 = 1 << 0;
/// `STATUS.BUSY`: a descriptor is being processed.
pub const STATUS_BUSY: u32 = 1 << 1;
/// `STATUS.DONE`: the last descriptor completed.
pub const STATUS_DONE: u32 = 1 << 2;
/// `STATUS.FAULT`: a fault is latched.
pub const STATUS_FAULT: u32 = 1 << 3;
/// `STATUS.KEY_VAULT_LOCKED`: the key vault rejects host reads.
pub const STATUS_KEY_VAULT_LOCKED: u32 = 1 << 4;

/// `IRQ.DONE`: completion interrupt pending.
pub const IRQ_DONE: u32 = 1 << 0;
/// `IRQ.FAULT`: fault interrupt pending.
pub const IRQ_FAULT: u32 = 1 << 1;
/// `IRQ.MAILBOX`: mailbox interrupt pending.
pub const IRQ_MAILBOX: u32 = 1 << 2;

// ---------------------------------------------------------------------------
// Mailbox window (offset 0x1000, size 4 KiB)
// ---------------------------------------------------------------------------

/// Host-to-device command FIFO.
pub const MAILBOX_COMMAND: u32 = 0x000;
/// Device-to-host response FIFO.
pub const MAILBOX_RESPONSE: u32 = 0x004;
/// Mailbox status.
pub const MAILBOX_STATUS: u32 = 0x008;
/// Mailbox FIFO depth.
pub const MAILBOX_DEPTH: u32 = 0x00C;

/// `MAILBOX_STATUS.EMPTY`: no response is pending.
pub const MAILBOX_STATUS_EMPTY: u32 = 1 << 0;
/// `MAILBOX_STATUS.FULL`: the command FIFO cannot accept more entries.
pub const MAILBOX_STATUS_FULL: u32 = 1 << 1;

// ---------------------------------------------------------------------------
// Instruction RAM window (offset 0x2000, size 16 KiB)
// ---------------------------------------------------------------------------

/// Bytes per microcode instruction.
pub const INSTRUCTION_BYTES: u32 = 16;
/// Number of microcode instructions.
pub const INSTRUCTION_COUNT: u32 = 1024;
/// Total instruction RAM size in bytes.
pub const INSTRUCTION_RAM_BYTES: u32 = INSTRUCTION_BYTES * INSTRUCTION_COUNT;

// ---------------------------------------------------------------------------
// Shared I/O window (offset 0x6000, size 32 KiB)
// ---------------------------------------------------------------------------

/// Shared input/output data register.
pub const SHARED_IO_DATA: u32 = 0x000;
/// Shared I/O transfer length.
pub const SHARED_IO_LENGTH: u32 = 0x004;
/// Shared I/O status.
pub const SHARED_IO_STATUS: u32 = 0x008;
/// Shared I/O capacity in bytes.
pub const SHARED_IO_CAPACITY: u32 = 0x00C;

/// Host-visible shared I/O capacity in bytes.
pub const SHARED_IO_BYTES: u32 = 32 * 1024;

// ---------------------------------------------------------------------------
// Key vault window (offset 0xE000, size 4 KiB)
// ---------------------------------------------------------------------------

/// Write-only key material register.
pub const KEY_VAULT_DATA: u32 = 0x000;
/// Key slot index.
pub const KEY_VAULT_INDEX: u32 = 0x004;
/// Commit the staged key.
pub const KEY_VAULT_COMMIT: u32 = 0x008;
/// Key vault status.
pub const KEY_VAULT_STATUS: u32 = 0x00C;
/// Hardware zeroize strobe.
pub const KEY_VAULT_ZEROIZE: u32 = 0x010;

/// `KEY_VAULT_STATUS.READY`: a key slot is available.
pub const KEY_VAULT_STATUS_READY: u32 = 1 << 0;
/// `KEY_VAULT_STATUS.COMMITTED`: a key is loaded.
pub const KEY_VAULT_STATUS_COMMITTED: u32 = 1 << 1;
/// `KEY_VAULT_STATUS.ZEROIZED`: the vault is empty.
pub const KEY_VAULT_STATUS_ZEROIZED: u32 = 1 << 2;

/// Value written to `KEY_VAULT_ZEROIZE` to request zeroization.
pub const KEY_VAULT_ZEROIZE_STROBE: u32 = 1;

// ---------------------------------------------------------------------------
// Reserved window (offset 0xF000, size 4 KiB)
// ---------------------------------------------------------------------------

/// Scratch register used by bring-up tests.
pub const RESERVED_SCRATCH: u32 = 0x000;
/// Read-only window magic value.
pub const RESERVED_MAGIC: u32 = 0x004;

/// Magic value returned by `RESERVED_MAGIC`.
pub const RESERVED_MAGIC_VALUE: u32 = 0x5046_0010;
