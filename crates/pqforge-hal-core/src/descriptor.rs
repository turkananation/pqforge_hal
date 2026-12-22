//! Descriptor and completion contract for the PQForge accelerator.
//!
//! Descriptors reference byte offsets inside the shared I/O window; addresses
//! outside that window are rejected before hardware is involved. The encoded
//! form is eight big-endian-independent 32-bit words so the same value can be
//! placed in a ring, a mailbox, or a C struct.

use pqforge_hal_regs::regs::{COMPLETION_SLOT_BYTES, DESCRIPTOR_SLOT_BYTES, SHARED_IO_BYTES};
use pqforge_hal_regs::{Error, Result};

/// Number of 32-bit words in an encoded descriptor.
pub const DESCRIPTOR_WORDS: usize = 8;
/// Encoded descriptor size in bytes.
pub const DESCRIPTOR_BYTES: usize = DESCRIPTOR_WORDS * 4;
/// Number of 32-bit words in an encoded completion.
pub const COMPLETION_WORDS: usize = 4;
/// Encoded completion size in bytes.
pub const COMPLETION_BYTES: usize = COMPLETION_WORDS * 4;
/// Maximum input length in bytes.
pub const MAX_INPUT_BYTES: u32 = SHARED_IO_BYTES;
/// Maximum output length in bytes.
pub const MAX_OUTPUT_BYTES: u32 = SHARED_IO_BYTES;
/// Required alignment for shared-I/O offsets.
pub const ADDRESS_ALIGNMENT: u32 = 4;
/// `FLAGS.LAST`: the descriptor ends the current batch.
pub const FLAG_LAST: u16 = 1 << 0;
/// `FLAGS.IRQ`: request a completion interrupt.
pub const FLAG_IRQ: u16 = 1 << 1;
/// Every flag bit defined by ABI version 1.
pub const FLAG_KNOWN_MASK: u16 = FLAG_LAST | FLAG_IRQ;

const DETAIL_FLAGS: u32 = 0x0201;
const DETAIL_INPUT_LEN: u32 = 0x0202;
const DETAIL_OUTPUT_LEN: u32 = 0x0203;
const DETAIL_ADDRESS: u32 = 0x0204;
const DETAIL_LENGTH: u32 = 0x0207;
const DETAIL_RESERVED: u32 = 0x0205;
const DETAIL_STATUS: u32 = 0x0206;

/// Accelerator operation selector.
#[repr(u16)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Opcode {
    /// ML-KEM forward NTT.
    NttMlKem = 1,
    /// ML-KEM inverse NTT.
    InttMlKem = 2,
    /// ML-DSA forward NTT.
    NttMlDsa = 3,
    /// ML-DSA inverse NTT.
    InttMlDsa = 4,
    /// SHA3-256 absorb/finalize.
    Sha3_256 = 16,
    /// SHAKE128 absorb/squeeze.
    Shake128 = 17,
    /// SHAKE256 absorb/squeeze.
    Shake256 = 18,
}

/// A validated byte range inside the shared I/O window.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IoRange {
    offset: u32,
    len: u32,
}

impl IoRange {
    /// Creates a range, rejecting misalignment and out-of-window bounds.
    pub const fn new(offset: u32, len: u32) -> Result<Self> {
        if !offset.is_multiple_of(ADDRESS_ALIGNMENT) {
            return Err(Error::invalid_argument(DETAIL_ADDRESS));
        }
        if len > SHARED_IO_BYTES {
            return Err(Error::out_of_range(DETAIL_LENGTH));
        }
        match offset.checked_add(len) {
            Some(end) if end <= SHARED_IO_BYTES => Ok(Self { offset, len }),
            _ => Err(Error::out_of_range(DETAIL_ADDRESS)),
        }
    }

    /// Returns the byte offset inside the shared I/O window.
    pub const fn offset(self) -> u32 {
        self.offset
    }

    /// Returns the range length in bytes.
    pub const fn len(self) -> u32 {
        self.len
    }

    /// Returns `true` for an empty range.
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    /// Returns the exclusive end offset.
    pub const fn end(self) -> Result<u32> {
        match self.offset.checked_add(self.len) {
            Some(end) => Ok(end),
            None => Err(Error::overflow(self.offset)),
        }
    }
}

impl Opcode {
    /// Decodes an opcode from its wire value.
    pub const fn from_raw(raw: u16) -> Result<Self> {
        match raw {
            1 => Ok(Self::NttMlKem),
            2 => Ok(Self::InttMlKem),
            3 => Ok(Self::NttMlDsa),
            4 => Ok(Self::InttMlDsa),
            16 => Ok(Self::Sha3_256),
            17 => Ok(Self::Shake128),
            18 => Ok(Self::Shake256),
            _ => Err(Error::unsupported(raw as u32)),
        }
    }

    /// Returns the wire value.
    pub const fn raw(self) -> u16 {
        self as u16
    }
}

/// A validated accelerator work request.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Descriptor {
    sequence: u32,
    opcode: Opcode,
    flags: u16,
    input_len: u32,
    output_len: u32,
    input_addr: u32,
    output_addr: u32,
    key_handle: u32,
    reserved: u32,
}

impl Descriptor {
    /// Creates and validates a descriptor.
    ///
    /// `input` and `output` are byte ranges inside the shared I/O window.
    /// `key_handle` zero means no key-vault key is required.
    pub const fn new(
        sequence: u32,
        opcode: Opcode,
        flags: u16,
        input: IoRange,
        output: IoRange,
        key_handle: u32,
    ) -> Result<Self> {
        let descriptor = Self {
            sequence,
            opcode,
            flags,
            input_len: input.len(),
            output_len: output.len(),
            input_addr: input.offset(),
            output_addr: output.offset(),
            key_handle,
            reserved: 0,
        };
        match descriptor.validate() {
            Ok(()) => Ok(descriptor),
            Err(error) => Err(error),
        }
    }

    /// Validates every field, returning the first violation.
    pub const fn validate(&self) -> Result<()> {
        if self.flags & !FLAG_KNOWN_MASK != 0 {
            return Err(Error::invalid_argument(DETAIL_FLAGS));
        }
        if self.input_len > MAX_INPUT_BYTES {
            return Err(Error::out_of_range(DETAIL_INPUT_LEN));
        }
        if self.output_len > MAX_OUTPUT_BYTES {
            return Err(Error::out_of_range(DETAIL_OUTPUT_LEN));
        }
        if !self.input_addr.is_multiple_of(ADDRESS_ALIGNMENT)
            || !self.output_addr.is_multiple_of(ADDRESS_ALIGNMENT)
        {
            return Err(Error::invalid_argument(DETAIL_ADDRESS));
        }
        match self.input_addr.checked_add(self.input_len) {
            Some(end) if end <= SHARED_IO_BYTES => {}
            _ => return Err(Error::out_of_range(DETAIL_ADDRESS)),
        }
        match self.output_addr.checked_add(self.output_len) {
            Some(end) if end <= SHARED_IO_BYTES => {}
            _ => return Err(Error::out_of_range(DETAIL_ADDRESS)),
        }
        if self.reserved != 0 {
            return Err(Error::invalid_argument(DETAIL_RESERVED));
        }
        Ok(())
    }

    /// Returns the caller-assigned sequence number.
    pub const fn sequence(&self) -> u32 {
        self.sequence
    }

    /// Returns the operation selector.
    pub const fn opcode(&self) -> Opcode {
        self.opcode
    }

    /// Returns the request flags.
    pub const fn flags(&self) -> u16 {
        self.flags
    }

    /// Returns the input length in bytes.
    pub const fn input_len(&self) -> u32 {
        self.input_len
    }

    /// Returns the output length in bytes.
    pub const fn output_len(&self) -> u32 {
        self.output_len
    }

    /// Returns the shared-I/O input offset.
    pub const fn input_addr(&self) -> u32 {
        self.input_addr
    }

    /// Returns the shared-I/O output offset.
    pub const fn output_addr(&self) -> u32 {
        self.output_addr
    }

    /// Returns the key-vault handle, or zero when no key is used.
    pub const fn key_handle(&self) -> u32 {
        self.key_handle
    }

    /// Returns the reserved word, always zero for validated descriptors.
    pub const fn reserved(&self) -> u32 {
        self.reserved
    }

    /// Encodes the descriptor as eight 32-bit words.
    pub const fn to_words(self) -> [u32; DESCRIPTOR_WORDS] {
        [
            self.sequence,
            (self.opcode.raw() as u32) | ((self.flags as u32) << 16),
            self.input_len,
            self.output_len,
            self.input_addr,
            self.output_addr,
            self.key_handle,
            self.reserved,
        ]
    }

    /// Decodes and validates a descriptor from eight 32-bit words.
    pub const fn from_words(words: [u32; DESCRIPTOR_WORDS]) -> Result<Self> {
        let [
            sequence,
            opcode_flags,
            input_len,
            output_len,
            input_addr,
            output_addr,
            key_handle,
            reserved,
        ] = words;
        let opcode = match Opcode::from_raw((opcode_flags & 0xFFFF) as u16) {
            Ok(opcode) => opcode,
            Err(error) => return Err(error),
        };
        let descriptor = Self {
            sequence,
            opcode,
            flags: (opcode_flags >> 16) as u16,
            input_len,
            output_len,
            input_addr,
            output_addr,
            key_handle,
            reserved,
        };
        match descriptor.validate() {
            Ok(()) => Ok(descriptor),
            Err(error) => Err(error),
        }
    }
}

/// A validated accelerator result.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Completion {
    sequence: u32,
    status: i32,
    output_len: u32,
    reserved: u32,
}

impl Completion {
    /// Creates a successful completion.
    pub const fn success(sequence: u32, output_len: u32) -> Result<Self> {
        if output_len > MAX_OUTPUT_BYTES {
            return Err(Error::out_of_range(DETAIL_OUTPUT_LEN));
        }
        Ok(Self {
            sequence,
            status: 0,
            output_len,
            reserved: 0,
        })
    }

    /// Creates a failed completion carrying a stable status code.
    pub const fn failure(sequence: u32, error: Error) -> Self {
        Self {
            sequence,
            status: error.status(),
            output_len: 0,
            reserved: 0,
        }
    }

    /// Returns the sequence number echoed from the descriptor.
    pub const fn sequence(&self) -> u32 {
        self.sequence
    }

    /// Returns the stable status code; zero means success.
    pub const fn status(&self) -> i32 {
        self.status
    }

    /// Returns `true` when the operation succeeded.
    pub const fn succeeded(&self) -> bool {
        self.status == 0
    }

    /// Returns the produced output length in bytes.
    pub const fn output_len(&self) -> u32 {
        self.output_len
    }

    /// Encodes the completion as four 32-bit words.
    pub const fn to_words(self) -> [u32; COMPLETION_WORDS] {
        [
            self.sequence,
            self.status as u32,
            self.output_len,
            self.reserved,
        ]
    }

    /// Decodes and validates a completion from four 32-bit words.
    pub const fn from_words(words: [u32; COMPLETION_WORDS]) -> Result<Self> {
        let [sequence, status, output_len, reserved] = words;
        let status = status as i32;
        if reserved != 0 {
            return Err(Error::invalid_argument(DETAIL_RESERVED));
        }
        if status == 0 && output_len > MAX_OUTPUT_BYTES {
            return Err(Error::out_of_range(DETAIL_OUTPUT_LEN));
        }
        if status != 0 && output_len != 0 {
            return Err(Error::invalid_argument(DETAIL_STATUS));
        }
        Ok(Self {
            sequence,
            status,
            output_len,
            reserved,
        })
    }
}

const _: () = assert!(core::mem::size_of::<Descriptor>() == DESCRIPTOR_BYTES);
const _: () = assert!(DESCRIPTOR_BYTES as u32 == DESCRIPTOR_SLOT_BYTES);
const _: () = assert!(core::mem::offset_of!(Descriptor, reserved) == 28);
const _: () = assert!(core::mem::size_of::<Completion>() == COMPLETION_BYTES);
const _: () = assert!(COMPLETION_BYTES as u32 == COMPLETION_SLOT_BYTES);
const _: () = assert!(core::mem::offset_of!(Completion, reserved) == 12);
