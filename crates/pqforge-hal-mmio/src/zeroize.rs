//! Zeroization helpers for registers and secret buffers.

use pqforge_hal_regs::Result;
use pqforge_hal_regs::regs::{KEY_VAULT_ZEROIZE, KEY_VAULT_ZEROIZE_STROBE};
use zeroize::Zeroize;

use crate::pointer::MmioRegion;

impl MmioRegion {
    /// Strobes the key vault's hardware zeroize register.
    pub fn hard_zeroize_key_vault(&self) -> Result<()> {
        self.write32(KEY_VAULT_ZEROIZE as usize, KEY_VAULT_ZEROIZE_STROBE)
    }
}

/// Overwrites every byte of `buffer` with zeros through [`Zeroize`].
pub fn zeroize_buffer(buffer: &mut [u8]) {
    buffer.zeroize();
}

/// Overwrites a fixed-size secret array with zeros through [`Zeroize`].
pub fn zeroize_array<const N: usize>(buffer: &mut [u8; N]) {
    buffer.zeroize();
}
