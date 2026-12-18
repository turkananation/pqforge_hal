//! Host-side request/response client over a byte transport.

use pqforge_hal_core::descriptor::{COMPLETION_WORDS, Completion, DESCRIPTOR_WORDS, Descriptor};
use pqforge_hal_regs::{Error, ErrorCode, Result};

use crate::frame::{Frame, FrameKind};

const DETAIL_SEQUENCE: u32 = 0x0901;
const DETAIL_KIND: u32 = 0x0902;
const DETAIL_WORDS: u32 = 0x0903;

/// A reliable byte-stream link to an accelerator.
///
/// Implementations must return exactly one encoded response per [`Transport::send`]
/// call, in order, or a typed error. They must never panic on malformed input.
pub trait Transport {
    /// Sends one complete encoded request.
    fn send(&mut self, bytes: &[u8]) -> Result<()>;

    /// Receives one complete encoded response.
    fn receive(&mut self) -> Result<Vec<u8>>;
}

/// Sequences descriptors over a [`Transport`] and decodes completions.
#[derive(Debug)]
pub struct HostClient<T: Transport> {
    transport: T,
    next_sequence: u32,
}

impl<T: Transport> HostClient<T> {
    /// Creates a client with sequence numbers starting at one.
    pub const fn new(transport: T) -> Self {
        Self {
            transport,
            next_sequence: 0,
        }
    }

    /// Returns the underlying transport.
    pub const fn transport(&self) -> &T {
        &self.transport
    }

    /// Returns the underlying transport mutably.
    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    /// Consumes the client and returns the transport.
    pub fn into_inner(self) -> T {
        self.transport
    }

    /// Submits one descriptor and waits for its completion.
    ///
    /// # Errors
    ///
    /// Returns a typed error for invalid descriptors, transport failures,
    /// protocol mismatches, and device error frames.
    pub fn submit(&mut self, descriptor: &Descriptor) -> Result<Completion> {
        descriptor.validate()?;
        let sequence = self
            .next_sequence
            .checked_add(1)
            .ok_or(Error::overflow(DETAIL_SEQUENCE))?;
        self.next_sequence = sequence;

        let payload = words_to_bytes(&descriptor.to_words());
        let request = Frame::new(FrameKind::Request, sequence, &payload)?;
        self.transport.send(&request.encode())?;

        let response_bytes = self.transport.receive()?;
        let response = Frame::decode(&response_bytes)?;
        if response.sequence() != sequence {
            return Err(Error::invalid_state(DETAIL_SEQUENCE));
        }
        match response.kind() {
            FrameKind::Error => Err(decode_error(&response)),
            FrameKind::Response => {
                let completion = Completion::from_words(bytes_to_words::<COMPLETION_WORDS>(
                    response.payload(),
                )?)?;
                if completion.sequence() != sequence {
                    return Err(Error::internal(DETAIL_SEQUENCE));
                }
                Ok(completion)
            }
            _ => Err(Error::invalid_argument(DETAIL_KIND)),
        }
    }
}

fn decode_error(response: &Frame<'_>) -> Error {
    match bytes_to_words::<2>(response.payload()) {
        Ok([status, detail]) => match ErrorCode::from_status(status as i32) {
            Some(code) => Error::new(code, detail),
            None => Error::internal(detail),
        },
        Err(error) => error,
    }
}

pub(crate) fn words_to_bytes(words: &[u32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(words.len().saturating_mul(4));
    for word in words {
        bytes.extend_from_slice(&word.to_be_bytes());
    }
    bytes
}

pub(crate) fn bytes_to_words<const N: usize>(bytes: &[u8]) -> Result<[u32; N]> {
    let expected = N.checked_mul(4).ok_or(Error::overflow(N as u32))?;
    if bytes.len() != expected {
        return Err(Error::length_mismatch(length_detail(bytes.len())));
    }
    let (chunks, remainder) = bytes.as_chunks::<4>();
    if !remainder.is_empty() {
        return Err(Error::internal(DETAIL_WORDS));
    }
    let mut words = [0_u32; N];
    for (word, chunk) in words.iter_mut().zip(chunks) {
        *word = u32::from_be_bytes(*chunk);
    }
    Ok(words)
}

fn length_detail(length: usize) -> u32 {
    length.min(u32::MAX as usize) as u32
}

const _: () = assert!(DESCRIPTOR_WORDS * 4 == pqforge_hal_core::descriptor::DESCRIPTOR_BYTES);
