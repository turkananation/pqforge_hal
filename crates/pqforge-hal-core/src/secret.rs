//! Fixed-size secret storage with zeroize-on-drop.

use core::fmt;

use subtle::{Choice, ConstantTimeEq};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// A fixed-size byte buffer for key material.
///
/// The buffer redacts its `Debug` output, compares in constant time, zeroizes
/// on drop, and never allocates.
pub struct SecretBytes<const N: usize> {
    bytes: [u8; N],
}

impl<const N: usize> SecretBytes<N> {
    /// Creates an all-zero secret.
    pub const fn zeroed() -> Self {
        Self { bytes: [0; N] }
    }

    /// Takes ownership of an existing byte array.
    pub const fn from_array(bytes: [u8; N]) -> Self {
        Self { bytes }
    }

    /// Returns the fixed length.
    pub const fn len(&self) -> usize {
        N
    }

    /// Returns `true` for zero-length secrets.
    pub const fn is_empty(&self) -> bool {
        N == 0
    }

    /// Borrows the secret as a slice.
    pub fn as_slice(&self) -> &[u8] {
        &self.bytes
    }

    /// Mutably borrows the secret as a slice.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        &mut self.bytes
    }

    /// Compares two secrets in constant time.
    pub fn ct_eq(&self, other: &Self) -> Choice {
        self.bytes.as_slice().ct_eq(other.bytes.as_slice())
    }

    /// Overwrites every byte with zero.
    pub fn zeroize(&mut self) {
        self.bytes.as_mut_slice().zeroize();
    }
}

impl<const N: usize> Zeroize for SecretBytes<N> {
    fn zeroize(&mut self) {
        SecretBytes::zeroize(self);
    }
}

impl<const N: usize> ZeroizeOnDrop for SecretBytes<N> {}

impl<const N: usize> Drop for SecretBytes<N> {
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl<const N: usize> ConstantTimeEq for SecretBytes<N> {
    fn ct_eq(&self, other: &Self) -> Choice {
        SecretBytes::ct_eq(self, other)
    }
}

impl<const N: usize> PartialEq for SecretBytes<N> {
    fn eq(&self, other: &Self) -> bool {
        bool::from(self.ct_eq(other))
    }
}

impl<const N: usize> Eq for SecretBytes<N> {}

impl<const N: usize> fmt::Debug for SecretBytes<N> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "SecretBytes<{N}>([REDACTED])")
    }
}
