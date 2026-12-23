//! In-memory accelerator and transport double.
//!
//! The engine is a deterministic stand-in, not a cryptographic
//! implementation: it exercises the descriptor, shared-I/O, key-handle, fault,
//! and framing contracts without claiming algorithmic correctness.

use std::collections::VecDeque;

use pqforge_hal_core::accelerator::{AcceleratorStatus, Capabilities, FAMILY_ALL, PqcAccelerator};
use pqforge_hal_core::descriptor::{Completion, DESCRIPTOR_WORDS, Descriptor};
use pqforge_hal_core::secret::SecretBytes;
use pqforge_hal_regs::regs::SHARED_IO_BYTES;
use pqforge_hal_regs::{Error, Result};

use crate::frame::{Frame, FrameKind};
use crate::host::{Transport, bytes_to_words, words_to_bytes};
use crate::sim::otp::SimOtp;
use crate::sim::se::SimSecureElement;

const KEY_BYTES: usize = 32;
const RING_DEPTH: u16 = 8;

const DETAIL_FAULTED: u32 = 0x0D01;
const DETAIL_KEY: u32 = 0x0D02;
const DETAIL_IO: u32 = 0x0D03;
const DETAIL_KEY_LEN: u32 = 0x0D04;
const DETAIL_RESPONSE_EMPTY: u32 = 0x0D05;
const DETAIL_REQUEST_KIND: u32 = 0x0D06;

/// Deterministic in-memory accelerator.
pub struct SimAccelerator {
    capabilities: Capabilities,
    shared_io: Vec<u8>,
    key: SecretBytes<KEY_BYTES>,
    key_loaded: bool,
    faulted: bool,
    otp: SimOtp,
    se: SimSecureElement,
}

impl SimAccelerator {
    /// Creates a ready accelerator advertising every algorithm family.
    ///
    /// # Errors
    ///
    /// Returns an error if the built-in capability constants are invalid.
    pub fn new() -> Result<Self> {
        let capabilities =
            Capabilities::new(1, FAMILY_ALL, SHARED_IO_BYTES, SHARED_IO_BYTES, RING_DEPTH)?;
        let io_bytes = usize::try_from(SHARED_IO_BYTES).map_err(|_| Error::internal(DETAIL_IO))?;
        Ok(Self {
            capabilities,
            shared_io: vec![0; io_bytes],
            key: SecretBytes::zeroed(),
            key_loaded: false,
            faulted: false,
            otp: SimOtp::new(),
            se: SimSecureElement::new(),
        })
    }

    /// Reads one OTP word.
    ///
    /// # Errors
    ///
    /// Rejects word indices outside the OTP array.
    pub fn otp_read(&self, word_index: u32) -> Result<u32> {
        self.otp.read(word_index)
    }

    /// Burns bits into one OTP word; irreversible and one-way.
    ///
    /// # Errors
    ///
    /// Rejects out-of-range words, values that would clear a burned bit, and
    /// regions that are not claimed and enabled.
    pub fn otp_burn(&mut self, word_index: u32, value: u32) -> Result<()> {
        self.otp.burn(word_index, value)
    }

    /// Reads one secure-element domain counter.
    ///
    /// # Errors
    ///
    /// Rejects an absent SE, an invalid domain, a latched SE, and a counter
    /// below its OTP floor.
    pub fn se_counter_read(&mut self, domain: u8) -> Result<u32> {
        let result = self.se.counter_read(domain);
        self.se.record(result)
    }

    /// Advances one secure-element domain counter; it never decrements.
    ///
    /// # Errors
    ///
    /// Rejects an absent SE, an invalid domain, a latched SE, a counter below
    /// its OTP floor, and a decreasing target.
    pub fn se_counter_advance(&mut self, domain: u8, target: u32) -> Result<u32> {
        let result = self.se.counter_advance(domain, target);
        self.se.record(result)
    }

    /// Raises one secure-element OTP floor; it never decreases.
    ///
    /// # Errors
    ///
    /// Rejects an absent SE, an invalid domain, a latched SE, and a
    /// decreasing floor.
    pub fn se_set_otp_floor(&mut self, domain: u8, floor: u32) -> Result<()> {
        let result = self.se.set_otp_floor(domain, floor);
        self.se.record(result)
    }

    /// Reads the secure-element status bits.
    ///
    /// # Errors
    ///
    /// Returns an unsupported error when no secure element is present.
    pub fn se_status(&self) -> Result<u8> {
        self.se.status()
    }

    /// Simulates a board without the secure element; tests only.
    pub fn set_secure_element_present(&mut self, present: bool) {
        self.se.set_present(present);
    }

    /// Copies host data into the shared I/O window.
    ///
    /// # Errors
    ///
    /// Rejects ranges outside the shared I/O window.
    pub fn write_shared_io(&mut self, offset: u32, data: &[u8]) -> Result<()> {
        let (start, end) = Self::io_bounds(offset, data.len())?;
        let target = self
            .shared_io
            .get_mut(start..end)
            .ok_or(Error::out_of_range(DETAIL_IO))?;
        target.copy_from_slice(data);
        Ok(())
    }

    /// Copies shared I/O data back to the host.
    ///
    /// # Errors
    ///
    /// Rejects ranges outside the shared I/O window.
    pub fn read_shared_io(&self, offset: u32, out: &mut [u8]) -> Result<()> {
        let (start, end) = Self::io_bounds(offset, out.len())?;
        let source = self
            .shared_io
            .get(start..end)
            .ok_or(Error::out_of_range(DETAIL_IO))?;
        out.copy_from_slice(source);
        Ok(())
    }

    /// Loads a 32-byte key into the simulated key vault.
    ///
    /// # Errors
    ///
    /// Rejects keys whose length is not 32 bytes.
    pub fn load_key(&mut self, key: &[u8]) -> Result<()> {
        if key.len() != KEY_BYTES {
            return Err(Error::length_mismatch(DETAIL_KEY_LEN));
        }
        self.key.as_mut_slice().copy_from_slice(key);
        self.key_loaded = true;
        Ok(())
    }

    /// Injects a sticky hardware fault.
    pub fn inject_fault(&mut self) {
        self.faulted = true;
    }

    fn io_bounds(offset: u32, len: usize) -> Result<(usize, usize)> {
        let start = usize::try_from(offset).map_err(|_| Error::out_of_range(DETAIL_IO))?;
        let end = start.checked_add(len).ok_or(Error::overflow(DETAIL_IO))?;
        let window = usize::try_from(SHARED_IO_BYTES).map_err(|_| Error::internal(DETAIL_IO))?;
        if end > window {
            return Err(Error::out_of_range(DETAIL_IO));
        }
        Ok((start, end))
    }

    fn transform(descriptor: &Descriptor, input: &[u8]) -> Result<Vec<u8>> {
        let output_len =
            usize::try_from(descriptor.output_len()).map_err(|_| Error::out_of_range(DETAIL_IO))?;
        let seed = match descriptor.opcode().raw().to_le_bytes() {
            [low, high] => low ^ high,
        };
        let mut output = Vec::with_capacity(output_len);
        for index in 0..output_len {
            let position = if input.is_empty() {
                0
            } else {
                index % input.len()
            };
            let source = match input.get(position) {
                Some(byte) => *byte,
                None => 0,
            };
            let mixed = source.wrapping_add(seed).wrapping_add((index % 256) as u8);
            output.push(mixed);
        }
        Ok(output)
    }
}

impl PqcAccelerator for SimAccelerator {
    fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    fn status(&self) -> AcceleratorStatus {
        if self.faulted {
            AcceleratorStatus::Faulted
        } else {
            AcceleratorStatus::Ready
        }
    }

    fn submit(&mut self, descriptor: &Descriptor) -> Result<Completion> {
        if self.faulted {
            return Err(Error::invalid_state(DETAIL_FAULTED));
        }
        descriptor.validate()?;
        if descriptor.key_handle() != 0 && !self.key_loaded {
            return Err(Error::invalid_state(DETAIL_KEY));
        }
        let input_start =
            usize::try_from(descriptor.input_addr()).map_err(|_| Error::out_of_range(DETAIL_IO))?;
        let input_end = input_start
            .checked_add(
                usize::try_from(descriptor.input_len())
                    .map_err(|_| Error::out_of_range(DETAIL_IO))?,
            )
            .ok_or(Error::overflow(DETAIL_IO))?;
        let input = self
            .shared_io
            .get(input_start..input_end)
            .ok_or(Error::out_of_range(DETAIL_IO))?;
        let output = Self::transform(descriptor, input)?;
        let output_start = usize::try_from(descriptor.output_addr())
            .map_err(|_| Error::out_of_range(DETAIL_IO))?;
        let output_end = output_start
            .checked_add(output.len())
            .ok_or(Error::overflow(DETAIL_IO))?;
        let target = self
            .shared_io
            .get_mut(output_start..output_end)
            .ok_or(Error::out_of_range(DETAIL_IO))?;
        target.copy_from_slice(&output);
        Completion::success(descriptor.sequence(), descriptor.output_len())
    }

    fn zeroize(&mut self) -> Result<()> {
        self.key.zeroize();
        self.key_loaded = false;
        Ok(())
    }
}

/// Loopback transport that runs framed requests through [`SimAccelerator`].
pub struct SimTransport {
    accelerator: SimAccelerator,
    responses: VecDeque<Vec<u8>>,
}

impl SimTransport {
    /// Creates a transport over a fresh simulated accelerator.
    ///
    /// # Errors
    ///
    /// Returns an error if the built-in capability constants are invalid.
    pub fn new() -> Result<Self> {
        Ok(Self {
            accelerator: SimAccelerator::new()?,
            responses: VecDeque::new(),
        })
    }

    /// Returns the simulated accelerator.
    pub const fn accelerator(&self) -> &SimAccelerator {
        &self.accelerator
    }

    /// Returns the simulated accelerator mutably.
    pub fn accelerator_mut(&mut self) -> &mut SimAccelerator {
        &mut self.accelerator
    }
}

impl Transport for SimTransport {
    fn send(&mut self, bytes: &[u8]) -> Result<()> {
        let frame = Frame::decode(bytes)?;
        if frame.kind() != FrameKind::Request {
            return Err(Error::invalid_argument(DETAIL_REQUEST_KIND));
        }
        let sequence = frame.sequence();
        let words = bytes_to_words::<DESCRIPTOR_WORDS>(frame.payload())?;
        let response = match Descriptor::from_words(words)
            .and_then(|descriptor| self.accelerator.submit(&descriptor))
        {
            Ok(completion) => {
                let payload = words_to_bytes(&completion.to_words());
                Frame::new(FrameKind::Response, sequence, &payload)?.encode()
            }
            Err(error) => {
                let payload = words_to_bytes(&[error.status() as u32, error.detail()]);
                Frame::new(FrameKind::Error, sequence, &payload)?.encode()
            }
        };
        self.responses.push_back(response);
        Ok(())
    }

    fn receive(&mut self) -> Result<Vec<u8>> {
        self.responses
            .pop_front()
            .ok_or(Error::invalid_state(DETAIL_RESPONSE_EMPTY))
    }
}
