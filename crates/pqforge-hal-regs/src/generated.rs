//! Generated register contract. Do not edit by hand.
//!
//! Source: `register_schema.toml`; regenerate with
//! `scripts/generate-register-schema.sh` and verify with
//! `scripts/check-register-schema.sh`.

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

/// One 32-byte ABI descriptor slot.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DescriptorSlot {
    /// Word 0: `sequence`.
    pub sequence: u32,
    /// Word 1: `opcode_flags`.
    pub opcode_flags: u32,
    /// Word 2: `input_len`.
    pub input_len: u32,
    /// Word 3: `output_len`.
    pub output_len: u32,
    /// Word 4: `input_addr`.
    pub input_addr: u32,
    /// Word 5: `output_addr`.
    pub output_addr: u32,
    /// Word 6: `key_handle`.
    pub key_handle: u32,
    /// Word 7: `reserved`.
    pub reserved: u32,
}

const _: () = assert!(core::mem::size_of::<DescriptorSlot>() == DESCRIPTOR_SLOT_BYTES as usize);

/// One 16-byte ABI completion slot.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompletionSlot {
    /// Word 0: `sequence`.
    pub sequence: u32,
    /// Word 1: `status`.
    pub status: u32,
    /// Word 2: `output_len`.
    pub output_len: u32,
    /// Word 3: `reserved`.
    pub reserved: u32,
}

const _: () = assert!(core::mem::size_of::<CompletionSlot>() == COMPLETION_SLOT_BYTES as usize);

/// One 16-byte microcode instruction.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Instruction {
    /// Word 0: `opcode`.
    pub opcode: u32,
    /// Word 1: `operand_a`.
    pub operand_a: u32,
    /// Word 2: `operand_b`.
    pub operand_b: u32,
    /// Word 3: `flags`.
    pub flags: u32,
}

const _: () = assert!(core::mem::size_of::<Instruction>() == INSTRUCTION_BYTES as usize);

// ---------------------------------------------------------------------------
// Window geometry
// ---------------------------------------------------------------------------

/// Base address of the accelerator window.
pub const ACCELERATOR_BASE: u32 = 0x3000_0000;
/// Total size of the accelerator window in bytes.
pub const ACCELERATOR_WINDOW_BYTES: u32 = 0x0001_0000;
/// Number of mapped windows.
pub const WINDOW_COUNT: u32 = 6;

/// Control, status, interrupt, and command registers, then the host-to-device descriptor ring.
pub const CSR_WINDOW_OFFSET: u32 = 0x0000_0000;
/// Size of the csr window in bytes.
pub const CSR_WINDOW_BYTES: u32 = 0x0000_1000;

/// Host/device mailbox registers, payload RAM, and the device-to-host completion ring.
pub const MAILBOX_WINDOW_OFFSET: u32 = 0x0000_1000;
/// Size of the mailbox window in bytes.
pub const MAILBOX_WINDOW_BYTES: u32 = 0x0000_1000;

/// Accelerator microcode RAM.
pub const INSTRUCTION_WINDOW_OFFSET: u32 = 0x0000_2000;
/// Size of the instruction window in bytes.
pub const INSTRUCTION_WINDOW_BYTES: u32 = 0x0000_4000;

/// Host-visible input/output data. No secrets may be stored here.
pub const SHARED_IO_WINDOW_OFFSET: u32 = 0x0000_6000;
/// Size of the shared_io window in bytes.
pub const SHARED_IO_WINDOW_BYTES: u32 = 0x0000_8000;

/// Write-only key material, slot index, commit strobe, and hardware zeroize.
pub const KEY_VAULT_WINDOW_OFFSET: u32 = 0x0000_E000;
/// Size of the key_vault window in bytes.
pub const KEY_VAULT_WINDOW_BYTES: u32 = 0x0000_1000;

/// Bring-up registers and the one-way OTP/eFuse array.
pub const RESERVED_WINDOW_OFFSET: u32 = 0x0000_F000;
/// Size of the reserved window in bytes.
pub const RESERVED_WINDOW_BYTES: u32 = 0x0000_1000;

// ---------------------------------------------------------------------------
// Registers and bit positions
// ---------------------------------------------------------------------------

/// Access policy of one register as seen from the bus master.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Access {
    /// Readable and writable.
    ReadWrite,
    /// Readable only.
    ReadOnly,
    /// Writable only; a read does not return stored data.
    WriteOnly,
    /// Readable; writing one clears the addressed latched bit.
    WriteOneToClear,
}

/// Control register.
pub const CSR_CTRL: u32 = 0x0000_0000;
/// Access policy of `CSR_CTRL`.
pub const CSR_CTRL_ACCESS: Access = Access::ReadWrite;
/// `CSR_CTRL.START`: bit 0.
pub const CTRL_START: u32 = 1 << 0;
/// `CSR_CTRL.RESET`: bit 1.
pub const CTRL_RESET: u32 = 1 << 1;
/// `CSR_CTRL.IRQ_ENABLE`: bit 2.
pub const CTRL_IRQ_ENABLE: u32 = 1 << 2;
/// `CSR_CTRL.ZEROIZE`: bit 3.
pub const CTRL_ZEROIZE: u32 = 1 << 3;

/// Read-only hardware status register.
pub const CSR_STATUS: u32 = 0x0000_0004;
/// Access policy of `CSR_STATUS`.
pub const CSR_STATUS_ACCESS: Access = Access::ReadOnly;
/// `CSR_STATUS.READY`: bit 0.
pub const STATUS_READY: u32 = 1 << 0;
/// `CSR_STATUS.BUSY`: bit 1.
pub const STATUS_BUSY: u32 = 1 << 1;
/// `CSR_STATUS.DONE`: bit 2.
pub const STATUS_DONE: u32 = 1 << 2;
/// `CSR_STATUS.FAULT`: bit 3.
pub const STATUS_FAULT: u32 = 1 << 3;
/// `CSR_STATUS.KEY_VAULT_LOCKED`: bit 4.
pub const STATUS_KEY_VAULT_LOCKED: u32 = 1 << 4;

/// Interrupt-pending register (write one to clear).
pub const CSR_IRQ: u32 = 0x0000_0008;
/// Access policy of `CSR_IRQ`.
pub const CSR_IRQ_ACCESS: Access = Access::ReadWrite;
/// `CSR_IRQ.DONE`: bit 0.
pub const IRQ_DONE: u32 = 1 << 0;
/// `CSR_IRQ.FAULT`: bit 1.
pub const IRQ_FAULT: u32 = 1 << 1;
/// `CSR_IRQ.MAILBOX`: bit 2.
pub const IRQ_MAILBOX: u32 = 1 << 2;

/// Interrupt-enable register; uses the same bits as CSR_IRQ.
pub const CSR_IRQ_ENABLE: u32 = 0x0000_000C;
/// Access policy of `CSR_IRQ_ENABLE`.
pub const CSR_IRQ_ENABLE_ACCESS: Access = Access::ReadWrite;

/// Command register.
pub const CSR_COMMAND: u32 = 0x0000_0010;
/// Access policy of `CSR_COMMAND`.
pub const CSR_COMMAND_ACCESS: Access = Access::ReadWrite;

/// Last error code.
pub const CSR_ERROR: u32 = 0x0000_0014;
/// Access policy of `CSR_ERROR`.
pub const CSR_ERROR_ACCESS: Access = Access::ReadWrite;

/// Command sequence number.
pub const CSR_SEQUENCE: u32 = 0x0000_0018;
/// Access policy of `CSR_SEQUENCE`.
pub const CSR_SEQUENCE_ACCESS: Access = Access::ReadWrite;

/// Host-to-device descriptor ring base address.
pub const CSR_DESCRIPTOR_ADDR: u32 = 0x0000_001C;
/// Access policy of `CSR_DESCRIPTOR_ADDR`.
pub const CSR_DESCRIPTOR_ADDR_ACCESS: Access = Access::ReadWrite;

/// Device-to-host completion ring base address.
pub const CSR_COMPLETION_ADDR: u32 = 0x0000_0020;
/// Access policy of `CSR_COMPLETION_ADDR`.
pub const CSR_COMPLETION_ADDR_ACCESS: Access = Access::ReadWrite;

/// Read-only version register: hardware ID in the upper half, ABI in the lower.
pub const CSR_VERSION: u32 = 0x0000_00FC;
/// Access policy of `CSR_VERSION`.
pub const CSR_VERSION_ACCESS: Access = Access::ReadOnly;

/// Tamper source latch. Hardware sets bits; software clears a bit by writing one to it.
pub const TAMPER_STATUS: u32 = 0x0000_0024;
/// Access policy of `TAMPER_STATUS`.
pub const TAMPER_STATUS_ACCESS: Access = Access::WriteOneToClear;
/// `TAMPER_STATUS.MESH`: bit 0.
pub const TAMPER_MESH: u32 = 1 << 0;
/// `TAMPER_STATUS.VOLTAGE`: bit 1.
pub const TAMPER_VOLTAGE: u32 = 1 << 1;
/// `TAMPER_STATUS.CLOCK`: bit 2.
pub const TAMPER_CLOCK: u32 = 1 << 2;
/// `TAMPER_STATUS.TEMPERATURE`: bit 3.
pub const TAMPER_TEMPERATURE: u32 = 1 << 3;
/// `TAMPER_STATUS.DEBUG`: bit 4.
pub const TAMPER_DEBUG: u32 = 1 << 4;
/// `TAMPER_STATUS.SOFTWARE`: bit 5.
pub const TAMPER_SOFTWARE: u32 = 1 << 5;

/// Write-only zeroize trigger. Writing ZEROIZE_TRIGGER_MAGIC starts an immediate hardware zeroize; any other value is ignored.
pub const ZEROIZE_TRIGGER: u32 = 0x0000_0028;
/// Access policy of `ZEROIZE_TRIGGER`.
pub const ZEROIZE_TRIGGER_ACCESS: Access = Access::WriteOnly;

/// Write-only windowed watchdog kick. Alternate WATCHDOG_KICK_SEQ0 and WATCHDOG_KICK_SEQ1 between WATCHDOG_MIN_TICKS and WATCHDOG_TIMEOUT_TICKS.
pub const WATCHDOG_KICK: u32 = 0x0000_002C;
/// Access policy of `WATCHDOG_KICK`.
pub const WATCHDOG_KICK_ACCESS: Access = Access::WriteOnly;

/// Non-production fault-injection latch for bring-up tests. Writes are refused when the production lock is set; even unlocked builds require FAULT_INJECT_UNLOCK_MAGIC first.
pub const FAULT_INJECT_DIAG: u32 = 0x0000_0030;
/// Access policy of `FAULT_INJECT_DIAG`.
pub const FAULT_INJECT_DIAG_ACCESS: Access = Access::ReadWrite;
/// `FAULT_INJECT_DIAG` is a non-production diagnostic register.
pub const FAULT_INJECT_DIAG_PRODUCTION_ALLOWED: bool = false;
/// `FAULT_INJECT_DIAG.TAMPER`: bit 0.
pub const FAULT_INJECT_TAMPER: u32 = 1 << 0;
/// `FAULT_INJECT_DIAG.CLOCK`: bit 1.
pub const FAULT_INJECT_CLOCK: u32 = 1 << 1;
/// `FAULT_INJECT_DIAG.VOLTAGE`: bit 2.
pub const FAULT_INJECT_VOLTAGE: u32 = 1 << 2;
/// `FAULT_INJECT_DIAG.STATE`: bit 3.
pub const FAULT_INJECT_STATE: u32 = 1 << 3;
/// `FAULT_INJECT_DIAG.ZEROIZE`: bit 4.
pub const FAULT_INJECT_ZEROIZE: u32 = 1 << 4;

/// Host-to-device ring head doorbell. The host publishes descriptors and then writes the head; the device reads it.
pub const H2D_HEAD_DOORBELL: u32 = 0x0000_0034;
/// Access policy of `H2D_HEAD_DOORBELL`.
pub const H2D_HEAD_DOORBELL_ACCESS: Access = Access::ReadWrite;

/// Host-to-device ring tail doorbell. The device writes the tail after consuming descriptors; the host reads it.
pub const H2D_TAIL_DOORBELL: u32 = 0x0000_0038;
/// Access policy of `H2D_TAIL_DOORBELL`.
pub const H2D_TAIL_DOORBELL_ACCESS: Access = Access::ReadWrite;

/// Host-to-device command FIFO.
pub const MAILBOX_COMMAND: u32 = 0x0000_0000;
/// Access policy of `MAILBOX_COMMAND`.
pub const MAILBOX_COMMAND_ACCESS: Access = Access::ReadWrite;

/// Device-to-host response FIFO.
pub const MAILBOX_RESPONSE: u32 = 0x0000_0004;
/// Access policy of `MAILBOX_RESPONSE`.
pub const MAILBOX_RESPONSE_ACCESS: Access = Access::ReadWrite;

/// Read-only mailbox FIFO status.
pub const MAILBOX_STATUS: u32 = 0x0000_0008;
/// Access policy of `MAILBOX_STATUS`.
pub const MAILBOX_STATUS_ACCESS: Access = Access::ReadOnly;
/// `MAILBOX_STATUS.EMPTY`: bit 0.
pub const MAILBOX_STATUS_EMPTY: u32 = 1 << 0;
/// `MAILBOX_STATUS.FULL`: bit 1.
pub const MAILBOX_STATUS_FULL: u32 = 1 << 1;

/// Mailbox FIFO depth.
pub const MAILBOX_DEPTH: u32 = 0x0000_000C;
/// Access policy of `MAILBOX_DEPTH`.
pub const MAILBOX_DEPTH_ACCESS: Access = Access::ReadWrite;

/// Device-to-host ring head doorbell. The device publishes completions and then writes the head; the host reads it.
pub const D2H_HEAD_DOORBELL: u32 = 0x0000_0C00;
/// Access policy of `D2H_HEAD_DOORBELL`.
pub const D2H_HEAD_DOORBELL_ACCESS: Access = Access::ReadWrite;

/// Device-to-host ring tail doorbell. The host writes the tail after consuming completions; the device reads it.
pub const D2H_TAIL_DOORBELL: u32 = 0x0000_0C04;
/// Access policy of `D2H_TAIL_DOORBELL`.
pub const D2H_TAIL_DOORBELL_ACCESS: Access = Access::ReadWrite;

/// Shared input/output data register.
pub const SHARED_IO_DATA: u32 = 0x0000_0000;
/// Access policy of `SHARED_IO_DATA`.
pub const SHARED_IO_DATA_ACCESS: Access = Access::ReadWrite;

/// Shared I/O transfer length.
pub const SHARED_IO_LENGTH: u32 = 0x0000_0004;
/// Access policy of `SHARED_IO_LENGTH`.
pub const SHARED_IO_LENGTH_ACCESS: Access = Access::ReadWrite;

/// Shared I/O status.
pub const SHARED_IO_STATUS: u32 = 0x0000_0008;
/// Access policy of `SHARED_IO_STATUS`.
pub const SHARED_IO_STATUS_ACCESS: Access = Access::ReadWrite;

/// Shared I/O capacity in bytes.
pub const SHARED_IO_CAPACITY: u32 = 0x0000_000C;
/// Access policy of `SHARED_IO_CAPACITY`.
pub const SHARED_IO_CAPACITY_ACCESS: Access = Access::ReadWrite;

/// Write-only key material register. A read never returns staged key bytes.
pub const KEY_VAULT_DATA: u32 = 0x0000_0000;
/// Access policy of `KEY_VAULT_DATA`.
pub const KEY_VAULT_DATA_ACCESS: Access = Access::WriteOnly;

/// Key slot index.
pub const KEY_VAULT_INDEX: u32 = 0x0000_0004;
/// Access policy of `KEY_VAULT_INDEX`.
pub const KEY_VAULT_INDEX_ACCESS: Access = Access::ReadWrite;

/// Commit the staged key.
pub const KEY_VAULT_COMMIT: u32 = 0x0000_0008;
/// Access policy of `KEY_VAULT_COMMIT`.
pub const KEY_VAULT_COMMIT_ACCESS: Access = Access::ReadWrite;

/// Key vault status.
pub const KEY_VAULT_STATUS: u32 = 0x0000_000C;
/// Access policy of `KEY_VAULT_STATUS`.
pub const KEY_VAULT_STATUS_ACCESS: Access = Access::ReadWrite;
/// `KEY_VAULT_STATUS.READY`: bit 0.
pub const KEY_VAULT_STATUS_READY: u32 = 1 << 0;
/// `KEY_VAULT_STATUS.COMMITTED`: bit 1.
pub const KEY_VAULT_STATUS_COMMITTED: u32 = 1 << 1;
/// `KEY_VAULT_STATUS.ZEROIZED`: bit 2.
pub const KEY_VAULT_STATUS_ZEROIZED: u32 = 1 << 2;

/// Hardware zeroize strobe.
pub const KEY_VAULT_ZEROIZE: u32 = 0x0000_0010;
/// Access policy of `KEY_VAULT_ZEROIZE`.
pub const KEY_VAULT_ZEROIZE_ACCESS: Access = Access::ReadWrite;

/// Scratch register used by bring-up tests.
pub const RESERVED_SCRATCH: u32 = 0x0000_0000;
/// Access policy of `RESERVED_SCRATCH`.
pub const RESERVED_SCRATCH_ACCESS: Access = Access::ReadWrite;

/// Read-only window magic value.
pub const RESERVED_MAGIC: u32 = 0x0000_0004;
/// Access policy of `RESERVED_MAGIC`.
pub const RESERVED_MAGIC_ACCESS: Access = Access::ReadOnly;

/// Secure-element status. PRESENT and READY are hardware state; ROLLBACK_LATCHED is sticky until reset.
pub const SE_STATUS: u32 = 0x0000_0008;
/// Access policy of `SE_STATUS`.
pub const SE_STATUS_ACCESS: Access = Access::ReadOnly;
/// `SE_STATUS.PRESENT`: bit 0.
pub const SE_STATUS_PRESENT: u32 = 1 << 0;
/// `SE_STATUS.READY`: bit 1.
pub const SE_STATUS_READY: u32 = 1 << 1;
/// `SE_STATUS.ROLLBACK_LATCHED`: bit 2.
pub const SE_STATUS_ROLLBACK_LATCHED: u32 = 1 << 2;

/// Secure-element domain selector. Values at or above SE_DOMAIN_COUNT are rejected.
pub const SE_DOMAIN: u32 = 0x0000_000C;
/// Access policy of `SE_DOMAIN`.
pub const SE_DOMAIN_ACCESS: Access = Access::ReadWrite;

/// Monotonic counter value of the selected domain.
pub const SE_COUNTER: u32 = 0x0000_0010;
/// Access policy of `SE_COUNTER`.
pub const SE_COUNTER_ACCESS: Access = Access::ReadOnly;

/// Write-to-advance target for the selected domain. Counters never decrement.
pub const SE_COUNTER_TARGET: u32 = 0x0000_0014;
/// Access policy of `SE_COUNTER_TARGET`.
pub const SE_COUNTER_TARGET_ACCESS: Access = Access::WriteOnly;

/// Write-to-burn OTP floor for the selected domain. Floors are one-way and never decrease.
pub const SE_OTP_FLOOR: u32 = 0x0000_0018;
/// Access policy of `SE_OTP_FLOOR`.
pub const SE_OTP_FLOOR_ACCESS: Access = Access::WriteOnly;

/// Current OTP floor of the selected domain.
pub const SE_OTP_FLOOR_VALUE: u32 = 0x0000_001C;
/// Access policy of `SE_OTP_FLOOR_VALUE`.
pub const SE_OTP_FLOOR_VALUE_ACCESS: Access = Access::ReadOnly;

/// Status code of the last secure-element operation; zero after success.
pub const SE_ERROR: u32 = 0x0000_0020;
/// Access policy of `SE_ERROR`.
pub const SE_ERROR_ACCESS: Access = Access::ReadOnly;

// ---------------------------------------------------------------------------
// ABI and policy constants
// ---------------------------------------------------------------------------

/// ABI version reported by `CSR.VERSION` and the C header.
pub const ABI_VERSION: u32 = 1;
/// Hardware identifier expected in `CSR.VERSION` bits 31..16.
pub const HARDWARE_ID: u32 = 0x0000_5046;
/// Words in one `DescriptorSlot`.
pub const DESCRIPTOR_SLOT_WORDS: u32 = 8;
/// Bytes in one `DescriptorSlot`.
pub const DESCRIPTOR_SLOT_BYTES: u32 = 32;
/// Words in one `CompletionSlot`.
pub const COMPLETION_SLOT_WORDS: u32 = 4;
/// Bytes in one `CompletionSlot`.
pub const COMPLETION_SLOT_BYTES: u32 = 16;
/// Words in one `Instruction`.
pub const INSTRUCTION_WORDS: u32 = 4;
/// Bytes in one `Instruction`.
pub const INSTRUCTION_BYTES: u32 = 16;
/// Number of microcode instructions.
pub const INSTRUCTION_COUNT: u32 = 1024;
/// Total instruction RAM size in bytes.
pub const INSTRUCTION_RAM_BYTES: u32 = INSTRUCTION_COUNT * INSTRUCTION_BYTES;
/// Value written to KEY_VAULT_ZEROIZE to request zeroization.
pub const KEY_VAULT_ZEROIZE_STROBE: u32 = 0x0000_0001;
/// Magic value returned by RESERVED_MAGIC.
pub const RESERVED_MAGIC_VALUE: u32 = 0x5046_0010;
/// Host-visible shared I/O capacity in bytes.
pub const SHARED_IO_BYTES: u32 = SHARED_IO_WINDOW_BYTES;
/// Mask of every implemented TAMPER_STATUS source bit.
pub const TAMPER_SOURCE_MASK: u32 = 0x0000_003F;
/// Only value accepted by ZEROIZE_TRIGGER; any other write is ignored.
pub const ZEROIZE_TRIGGER_MAGIC: u32 = 0xDEAD_55AA;
/// First value of the alternating windowed-watchdog kick sequence.
pub const WATCHDOG_KICK_SEQ0: u32 = 0x5A5A_A5A5;
/// Second value of the alternating windowed-watchdog kick sequence.
pub const WATCHDOG_KICK_SEQ1: u32 = 0xA5A5_5A5A;
/// Earliest tick at which a watchdog kick is accepted (closed-window bound).
pub const WATCHDOG_MIN_TICKS: u32 = 0x0000_0010;
/// Ticks after the last accepted kick at which the watchdog expires.
pub const WATCHDOG_TIMEOUT_TICKS: u32 = 0x0000_0400;
/// Value written to FAULT_INJECT_DIAG to arm non-production fault injection; refused when the production lock is set.
pub const FAULT_INJECT_UNLOCK_MAGIC: u32 = 0x4649_554C;
/// Number of secure-element counter domains; valid domain values are less than SE_DOMAIN_COUNT.
pub const SE_DOMAIN_COUNT: u32 = 0x0000_0005;

// ---------------------------------------------------------------------------
// Rings, payload RAM, and one-way storage
// ---------------------------------------------------------------------------

/// Host-to-device descriptor ring: 64 slots of the 32-byte ABI descriptor.
pub const H2D_RING_OFFSET: u32 = 0x0000_0800;
/// Absolute offset of `h2d_ring` from the accelerator base.
pub const H2D_RING_ABSOLUTE_OFFSET: u32 = CSR_WINDOW_OFFSET + H2D_RING_OFFSET;
/// Size of `h2d_ring` in bytes.
pub const H2D_RING_BYTES: u32 = 0x0000_0800;
/// Number of entries in `h2d_ring`.
pub const H2D_RING_ENTRIES: u32 = 64;
/// Bytes per entry in `h2d_ring`.
pub const H2D_RING_ENTRY_BYTES: u32 = 32;

/// Mailbox packet payload transaction window.
pub const MAILBOX_PAYLOAD_OFFSET: u32 = 0x0000_0100;
/// Absolute offset of `mailbox_payload` from the accelerator base.
pub const MAILBOX_PAYLOAD_ABSOLUTE_OFFSET: u32 = MAILBOX_WINDOW_OFFSET + MAILBOX_PAYLOAD_OFFSET;
/// Size of `mailbox_payload` in bytes.
pub const MAILBOX_PAYLOAD_BYTES: u32 = 0x0000_0700;

/// Device-to-host completion ring: 64 slots of the 16-byte ABI completion.
pub const D2H_RING_OFFSET: u32 = 0x0000_0800;
/// Absolute offset of `d2h_ring` from the accelerator base.
pub const D2H_RING_ABSOLUTE_OFFSET: u32 = MAILBOX_WINDOW_OFFSET + D2H_RING_OFFSET;
/// Size of `d2h_ring` in bytes.
pub const D2H_RING_BYTES: u32 = 0x0000_0400;
/// Number of entries in `d2h_ring`.
pub const D2H_RING_ENTRIES: u32 = 64;
/// Bytes per entry in `d2h_ring`.
pub const D2H_RING_ENTRY_BYTES: u32 = 16;

/// One-way OTP/eFuse array for anti-rollback, debug lock, and provisioning state. Never inside the mailbox window.
pub const OTP_OFFSET: u32 = 0x0000_0800;
/// Absolute offset of `otp` from the accelerator base.
pub const OTP_ABSOLUTE_OFFSET: u32 = RESERVED_WINDOW_OFFSET + OTP_OFFSET;
/// Size of `otp` in bytes.
pub const OTP_BYTES: u32 = 0x0000_0800;

// ---------------------------------------------------------------------------
// Window blocks
// ---------------------------------------------------------------------------

/// Control, status, interrupt, and command registers plus the host-to-device ring.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CsrBlock {
    /// `ctrl`.
    pub ctrl: u32,
    /// `status`.
    pub status: u32,
    /// `irq`.
    pub irq: u32,
    /// `irq_enable`.
    pub irq_enable: u32,
    /// `command`.
    pub command: u32,
    /// `error`.
    pub error: u32,
    /// `sequence`.
    pub sequence: u32,
    /// `descriptor_addr`.
    pub descriptor_addr: u32,
    /// `completion_addr`.
    pub completion_addr: u32,
    /// `tamper_status`.
    pub tamper_status: u32,
    /// `zeroize_trigger`.
    pub zeroize_trigger: u32,
    /// `watchdog_kick`.
    pub watchdog_kick: u32,
    /// `fault_inject_diag`.
    pub fault_inject_diag: u32,
    /// `h2d_head_doorbell`.
    pub h2d_head_doorbell: u32,
    /// `h2d_tail_doorbell`.
    pub h2d_tail_doorbell: u32,
    /// Reserved.
    pub reserved_0: [u8; 192],
    /// `version`.
    pub version: u32,
    /// Reserved.
    pub reserved_1: [u8; 1792],
    /// `h2d_ring`.
    pub h2d_ring: [DescriptorSlot; H2D_RING_ENTRIES as usize],
}

const _: () = assert!(core::mem::size_of::<CsrBlock>() == CSR_WINDOW_BYTES as usize);
const _: () = assert!(core::mem::offset_of!(CsrBlock, ctrl) == 0);
const _: () = assert!(core::mem::offset_of!(CsrBlock, status) == 4);
const _: () = assert!(core::mem::offset_of!(CsrBlock, irq) == 8);
const _: () = assert!(core::mem::offset_of!(CsrBlock, irq_enable) == 12);
const _: () = assert!(core::mem::offset_of!(CsrBlock, command) == 16);
const _: () = assert!(core::mem::offset_of!(CsrBlock, error) == 20);
const _: () = assert!(core::mem::offset_of!(CsrBlock, sequence) == 24);
const _: () = assert!(core::mem::offset_of!(CsrBlock, descriptor_addr) == 28);
const _: () = assert!(core::mem::offset_of!(CsrBlock, completion_addr) == 32);
const _: () = assert!(core::mem::offset_of!(CsrBlock, tamper_status) == 36);
const _: () = assert!(core::mem::offset_of!(CsrBlock, zeroize_trigger) == 40);
const _: () = assert!(core::mem::offset_of!(CsrBlock, watchdog_kick) == 44);
const _: () = assert!(core::mem::offset_of!(CsrBlock, fault_inject_diag) == 48);
const _: () = assert!(core::mem::offset_of!(CsrBlock, h2d_head_doorbell) == 52);
const _: () = assert!(core::mem::offset_of!(CsrBlock, h2d_tail_doorbell) == 56);
const _: () = assert!(core::mem::offset_of!(CsrBlock, version) == 252);
const _: () = assert!(core::mem::offset_of!(CsrBlock, h2d_ring) == 2048);

/// Mailbox FIFO registers, payload RAM, and the device-to-host ring.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MailboxBlock {
    /// `command`.
    pub command: u32,
    /// `response`.
    pub response: u32,
    /// `status`.
    pub status: u32,
    /// `depth`.
    pub depth: u32,
    /// Reserved.
    pub reserved_0: [u8; 240],
    /// `payload`.
    pub payload: [u8; MAILBOX_PAYLOAD_BYTES as usize],
    /// `d2h_ring`.
    pub d2h_ring: [CompletionSlot; D2H_RING_ENTRIES as usize],
    /// `d2h_head_doorbell`.
    pub d2h_head_doorbell: u32,
    /// `d2h_tail_doorbell`.
    pub d2h_tail_doorbell: u32,
    /// Reserved to the window boundary.
    pub reserved_1: [u8; 1016],
}

const _: () = assert!(core::mem::size_of::<MailboxBlock>() == MAILBOX_WINDOW_BYTES as usize);
const _: () = assert!(core::mem::offset_of!(MailboxBlock, command) == 0);
const _: () = assert!(core::mem::offset_of!(MailboxBlock, response) == 4);
const _: () = assert!(core::mem::offset_of!(MailboxBlock, status) == 8);
const _: () = assert!(core::mem::offset_of!(MailboxBlock, depth) == 12);
const _: () = assert!(core::mem::offset_of!(MailboxBlock, payload) == 256);
const _: () = assert!(core::mem::offset_of!(MailboxBlock, d2h_ring) == 2048);
const _: () = assert!(core::mem::offset_of!(MailboxBlock, d2h_head_doorbell) == 3072);
const _: () = assert!(core::mem::offset_of!(MailboxBlock, d2h_tail_doorbell) == 3076);

/// Microcode instruction RAM.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct InstructionRam {
    /// `entries`.
    pub entries: [Instruction; 1024],
}

const _: () = assert!(core::mem::size_of::<InstructionRam>() == INSTRUCTION_WINDOW_BYTES as usize);
const _: () = assert!(core::mem::offset_of!(InstructionRam, entries) == 0);

/// Host-visible shared input/output registers.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SharedIoBlock {
    /// `data`.
    pub data: u32,
    /// `length`.
    pub length: u32,
    /// `status`.
    pub status: u32,
    /// `capacity`.
    pub capacity: u32,
    /// Reserved to the window boundary.
    pub reserved_0: [u8; 32752],
}

const _: () = assert!(core::mem::size_of::<SharedIoBlock>() == SHARED_IO_WINDOW_BYTES as usize);
const _: () = assert!(core::mem::offset_of!(SharedIoBlock, data) == 0);
const _: () = assert!(core::mem::offset_of!(SharedIoBlock, length) == 4);
const _: () = assert!(core::mem::offset_of!(SharedIoBlock, status) == 8);
const _: () = assert!(core::mem::offset_of!(SharedIoBlock, capacity) == 12);

/// Write-only key vault registers.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KeyVaultBlock {
    /// `data`.
    pub data: u32,
    /// `index`.
    pub index: u32,
    /// `commit`.
    pub commit: u32,
    /// `status`.
    pub status: u32,
    /// `zeroize`.
    pub zeroize: u32,
    /// Reserved to the window boundary.
    pub reserved_0: [u8; 4076],
}

const _: () = assert!(core::mem::size_of::<KeyVaultBlock>() == KEY_VAULT_WINDOW_BYTES as usize);
const _: () = assert!(core::mem::offset_of!(KeyVaultBlock, data) == 0);
const _: () = assert!(core::mem::offset_of!(KeyVaultBlock, index) == 4);
const _: () = assert!(core::mem::offset_of!(KeyVaultBlock, commit) == 8);
const _: () = assert!(core::mem::offset_of!(KeyVaultBlock, status) == 12);
const _: () = assert!(core::mem::offset_of!(KeyVaultBlock, zeroize) == 16);

/// Bring-up registers and the one-way OTP/eFuse array.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ReservedBlock {
    /// `scratch`.
    pub scratch: u32,
    /// `magic`.
    pub magic: u32,
    /// `se_status`.
    pub se_status: u32,
    /// `se_domain`.
    pub se_domain: u32,
    /// `se_counter`.
    pub se_counter: u32,
    /// `se_counter_target`.
    pub se_counter_target: u32,
    /// `se_otp_floor`.
    pub se_otp_floor: u32,
    /// `se_otp_floor_value`.
    pub se_otp_floor_value: u32,
    /// `se_error`.
    pub se_error: u32,
    /// Reserved.
    pub reserved_0: [u8; 2012],
    /// `otp`.
    pub otp: [u8; OTP_BYTES as usize],
}

const _: () = assert!(core::mem::size_of::<ReservedBlock>() == RESERVED_WINDOW_BYTES as usize);
const _: () = assert!(core::mem::offset_of!(ReservedBlock, scratch) == 0);
const _: () = assert!(core::mem::offset_of!(ReservedBlock, magic) == 4);
const _: () = assert!(core::mem::offset_of!(ReservedBlock, se_status) == 8);
const _: () = assert!(core::mem::offset_of!(ReservedBlock, se_domain) == 12);
const _: () = assert!(core::mem::offset_of!(ReservedBlock, se_counter) == 16);
const _: () = assert!(core::mem::offset_of!(ReservedBlock, se_counter_target) == 20);
const _: () = assert!(core::mem::offset_of!(ReservedBlock, se_otp_floor) == 24);
const _: () = assert!(core::mem::offset_of!(ReservedBlock, se_otp_floor_value) == 28);
const _: () = assert!(core::mem::offset_of!(ReservedBlock, se_error) == 32);
const _: () = assert!(core::mem::offset_of!(ReservedBlock, otp) == 2048);

// ---------------------------------------------------------------------------
// Structural invariants
// ---------------------------------------------------------------------------

const _: () = assert!(CSR_WINDOW_OFFSET + CSR_WINDOW_BYTES <= MAILBOX_WINDOW_OFFSET);
const _: () = assert!(MAILBOX_WINDOW_OFFSET + MAILBOX_WINDOW_BYTES <= INSTRUCTION_WINDOW_OFFSET);
const _: () =
    assert!(INSTRUCTION_WINDOW_OFFSET + INSTRUCTION_WINDOW_BYTES <= SHARED_IO_WINDOW_OFFSET);
const _: () = assert!(SHARED_IO_WINDOW_OFFSET + SHARED_IO_WINDOW_BYTES <= KEY_VAULT_WINDOW_OFFSET);
const _: () = assert!(KEY_VAULT_WINDOW_OFFSET + KEY_VAULT_WINDOW_BYTES <= RESERVED_WINDOW_OFFSET);
const _: () = assert!(RESERVED_WINDOW_OFFSET + RESERVED_WINDOW_BYTES <= ACCELERATOR_WINDOW_BYTES);
const _: () = assert!(H2D_RING_BYTES == H2D_RING_ENTRIES * H2D_RING_ENTRY_BYTES);
const _: () = assert!(H2D_RING_OFFSET.is_multiple_of(4));
const _: () = assert!(MAILBOX_PAYLOAD_OFFSET.is_multiple_of(4));
const _: () = assert!(D2H_RING_BYTES == D2H_RING_ENTRIES * D2H_RING_ENTRY_BYTES);
const _: () = assert!(D2H_RING_OFFSET.is_multiple_of(4));
const _: () = assert!(OTP_OFFSET.is_multiple_of(4));
const _: () = assert!(
    OTP_ABSOLUTE_OFFSET + OTP_BYTES <= MAILBOX_WINDOW_OFFSET
        || OTP_ABSOLUTE_OFFSET >= MAILBOX_WINDOW_OFFSET + MAILBOX_WINDOW_BYTES
);
