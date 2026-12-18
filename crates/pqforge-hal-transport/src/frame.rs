//! Length-prefixed transport frames with CRC-32C.
//!
//! Wire format (big-endian):
//!
//! ```text
//! offset  size  field
//! 0       2     magic 0x5046
//! 2       1     version (1)
//! 3       1     kind
//! 4       4     sequence
//! 8       2     payload length
//! 10      2     reserved (0)
//! 12      N     payload
//! 12+N    4     CRC-32C over header and payload
//! ```

use crate::crc32c::crc32c;
use crate::error::{Error, Result};

/// Frame magic value (`"PF"`).
pub const FRAME_MAGIC: u16 = 0x5046;
/// Frame format version.
pub const FRAME_VERSION: u8 = 1;
/// Header size in bytes.
pub const HEADER_BYTES: usize = 12;
/// CRC trailer size in bytes.
pub const CRC_BYTES: usize = 4;
/// Maximum payload size in bytes.
pub const MAX_PAYLOAD_BYTES: usize = 4096;
/// Maximum encoded frame size in bytes.
pub const MAX_FRAME_BYTES: usize = HEADER_BYTES + MAX_PAYLOAD_BYTES + CRC_BYTES;

const DETAIL_LENGTH: u32 = 0x0801;
const DETAIL_MAGIC: u32 = 0x0802;
const DETAIL_VERSION: u32 = 0x0803;
const DETAIL_KIND: u32 = 0x0804;
const DETAIL_RESERVED: u32 = 0x0805;
const DETAIL_PAYLOAD: u32 = 0x0806;
const DETAIL_CRC: u32 = 0x0807;

/// Frame role.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrameKind {
    /// Host-to-device request.
    Request = 1,
    /// Device-to-host response.
    Response = 2,
    /// Unsolicited device interrupt.
    Interrupt = 3,
    /// Typed device error.
    Error = 4,
}

impl FrameKind {
    /// Decodes a frame kind.
    pub const fn from_raw(raw: u8) -> Result<Self> {
        match raw {
            1 => Ok(Self::Request),
            2 => Ok(Self::Response),
            3 => Ok(Self::Interrupt),
            4 => Ok(Self::Error),
            _ => Err(Error::invalid_argument(DETAIL_KIND)),
        }
    }

    /// Returns the wire value.
    pub const fn raw(self) -> u8 {
        self as u8
    }
}

/// A validated frame borrowing its payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Frame<'a> {
    kind: FrameKind,
    sequence: u32,
    payload: &'a [u8],
}

impl<'a> Frame<'a> {
    /// Creates a frame, rejecting payloads above [`MAX_PAYLOAD_BYTES`].
    pub fn new(kind: FrameKind, sequence: u32, payload: &'a [u8]) -> Result<Self> {
        if payload.len() > MAX_PAYLOAD_BYTES {
            return Err(Error::out_of_range(DETAIL_PAYLOAD));
        }
        Ok(Self {
            kind,
            sequence,
            payload,
        })
    }

    /// Returns the frame kind.
    pub const fn kind(&self) -> FrameKind {
        self.kind
    }

    /// Returns the sequence number.
    pub const fn sequence(&self) -> u32 {
        self.sequence
    }

    /// Returns the payload.
    pub const fn payload(&self) -> &'a [u8] {
        self.payload
    }

    /// Encodes the frame with header and CRC trailer.
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER_BYTES + self.payload.len() + CRC_BYTES);
        bytes.extend_from_slice(&FRAME_MAGIC.to_be_bytes());
        bytes.push(FRAME_VERSION);
        bytes.push(self.kind.raw());
        bytes.extend_from_slice(&self.sequence.to_be_bytes());
        // The payload was bounded by `new`, so it always fits in a u16.
        bytes.extend_from_slice(&(self.payload.len() as u16).to_be_bytes());
        bytes.extend_from_slice(&0_u16.to_be_bytes());
        bytes.extend_from_slice(self.payload);
        let checksum = crc32c(&bytes);
        bytes.extend_from_slice(&checksum.to_be_bytes());
        bytes
    }

    /// Decodes and validates a frame.
    ///
    /// # Errors
    ///
    /// Rejects truncated or trailing bytes, a wrong magic or version, an
    /// unknown kind, a non-zero reserved field, an oversized payload, and a
    /// CRC mismatch.
    pub fn decode(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() < HEADER_BYTES + CRC_BYTES {
            return Err(Error::length_mismatch(DETAIL_LENGTH));
        }
        if read_u16(bytes, 0)? != FRAME_MAGIC {
            return Err(Error::invalid_argument(DETAIL_MAGIC));
        }
        if read_u8(bytes, 2)? != FRAME_VERSION {
            return Err(Error::unsupported(DETAIL_VERSION));
        }
        let kind = FrameKind::from_raw(read_u8(bytes, 3)?)?;
        let sequence = read_u32(bytes, 4)?;
        let payload_len = usize::from(read_u16(bytes, 8)?);
        if payload_len > MAX_PAYLOAD_BYTES {
            return Err(Error::out_of_range(DETAIL_PAYLOAD));
        }
        if read_u16(bytes, 10)? != 0 {
            return Err(Error::invalid_argument(DETAIL_RESERVED));
        }
        let crc_offset = HEADER_BYTES
            .checked_add(payload_len)
            .ok_or(Error::overflow(DETAIL_LENGTH))?;
        let expected_len = crc_offset
            .checked_add(CRC_BYTES)
            .ok_or(Error::overflow(DETAIL_LENGTH))?;
        if bytes.len() != expected_len {
            return Err(Error::length_mismatch(DETAIL_LENGTH));
        }
        let payload = bytes
            .get(HEADER_BYTES..crc_offset)
            .ok_or(Error::length_mismatch(DETAIL_PAYLOAD))?;
        let provided = read_u32(bytes, crc_offset)?;
        let computed = crc32c(
            bytes
                .get(..crc_offset)
                .ok_or(Error::length_mismatch(DETAIL_LENGTH))?,
        );
        if provided != computed {
            return Err(Error::invalid_argument(DETAIL_CRC));
        }
        Ok(Self {
            kind,
            sequence,
            payload,
        })
    }
}

fn read_u8(bytes: &[u8], offset: usize) -> Result<u8> {
    match bytes.get(offset) {
        Some(value) => Ok(*value),
        None => Err(Error::length_mismatch(DETAIL_LENGTH)),
    }
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16> {
    let end = offset
        .checked_add(2)
        .ok_or(Error::overflow(DETAIL_LENGTH))?;
    match bytes.get(offset..end) {
        Some([high, low]) => Ok(u16::from_be_bytes([*high, *low])),
        _ => Err(Error::length_mismatch(DETAIL_LENGTH)),
    }
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32> {
    let end = offset
        .checked_add(4)
        .ok_or(Error::overflow(DETAIL_LENGTH))?;
    match bytes.get(offset..end) {
        Some([a, b, c, d]) => Ok(u32::from_be_bytes([*a, *b, *c, *d])),
        _ => Err(Error::length_mismatch(DETAIL_LENGTH)),
    }
}

#[cfg(test)]
mod tests {
    use super::{Frame, FrameKind, MAX_PAYLOAD_BYTES};

    #[test]
    fn frames_roundtrip_with_and_without_payload() -> crate::Result<()> {
        for payload in [&[][..], &[1_u8, 2, 3][..], &[0xAA; MAX_PAYLOAD_BYTES][..]] {
            let frame = Frame::new(FrameKind::Request, 7, payload)?;
            let encoded = frame.encode();
            assert_eq!(Frame::decode(&encoded), Ok(frame));
        }
        Ok(())
    }

    #[test]
    fn oversized_payloads_are_rejected_before_encoding() {
        let payload = [0_u8; MAX_PAYLOAD_BYTES + 1];
        assert!(Frame::new(FrameKind::Request, 1, &payload).is_err());
    }

    #[test]
    fn corrupted_crc_is_rejected() -> crate::Result<()> {
        let frame = Frame::new(FrameKind::Response, 1, &[1, 2, 3])?;
        let mut encoded = frame.encode();
        if let Some(last) = encoded.last_mut() {
            *last ^= 0xFF;
        }
        assert!(Frame::decode(&encoded).is_err());
        Ok(())
    }

    #[test]
    fn truncated_and_extended_frames_are_rejected() -> crate::Result<()> {
        let frame = Frame::new(FrameKind::Response, 1, &[1, 2, 3])?;
        let encoded = frame.encode();
        if let Some((_, truncated)) = encoded.split_last() {
            assert!(Frame::decode(truncated).is_err());
        }
        let mut extended = encoded.clone();
        extended.push(0);
        assert!(Frame::decode(&extended).is_err());
        Ok(())
    }

    #[test]
    fn bad_magic_version_kind_and_reserved_are_rejected() -> crate::Result<()> {
        let frame = Frame::new(FrameKind::Interrupt, 1, &[])?;
        let encoded = frame.encode();

        let mut bad_magic = encoded.clone();
        if let Some(first) = bad_magic.first_mut() {
            *first ^= 0xFF;
        }
        assert!(Frame::decode(&bad_magic).is_err());

        let mut bad_version = encoded.clone();
        if let Some(version) = bad_version.get_mut(2) {
            *version = 2;
        }
        assert!(Frame::decode(&bad_version).is_err());

        let mut bad_kind = encoded.clone();
        if let Some(kind) = bad_kind.get_mut(3) {
            *kind = 9;
        }
        assert!(Frame::decode(&bad_kind).is_err());

        let mut bad_reserved = encoded;
        if let Some(reserved) = bad_reserved.get_mut(11) {
            *reserved = 1;
        }
        assert!(Frame::decode(&bad_reserved).is_err());
        Ok(())
    }
}
