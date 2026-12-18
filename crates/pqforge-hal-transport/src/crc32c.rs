//! CRC-32C (Castagnoli) used by transport frames.

/// Reversed CRC-32C polynomial.
pub const CRC32C_POLYNOMIAL: u32 = 0x82F6_3B78;
/// Check value for the ASCII string `123456789`.
pub const CRC32C_CHECK: u32 = 0xE306_9283;

fn update(mut crc: u32, byte: u8) -> u32 {
    crc ^= u32::from(byte);
    for _ in 0..8 {
        crc = if crc & 1 != 0 {
            (crc >> 1) ^ CRC32C_POLYNOMIAL
        } else {
            crc >> 1
        };
    }
    crc
}

/// Computes the CRC-32C of `bytes`.
pub fn crc32c(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for byte in bytes {
        crc = update(crc, *byte);
    }
    !crc
}

/// Incremental CRC-32C state for streaming callers.
#[derive(Clone, Copy, Debug)]
pub struct Crc32c {
    state: u32,
}

impl Crc32c {
    /// Creates a fresh CRC state.
    pub const fn new() -> Self {
        Self { state: !0_u32 }
    }

    /// Absorbs one byte.
    pub fn update(&mut self, byte: u8) {
        self.state = update(self.state, byte);
    }

    /// Absorbs a slice.
    pub fn update_slice(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.update(*byte);
        }
    }

    /// Returns the finalized checksum.
    pub const fn finalize(&self) -> u32 {
        !self.state
    }
}

impl Default for Crc32c {
    fn default() -> Self {
        Self::new()
    }
}
