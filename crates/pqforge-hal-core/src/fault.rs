//! Fault classification and latching.

/// One class of accelerator fault.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FaultKind {
    /// A register or DMA access failed.
    BusError = 1,
    /// An operation did not complete in time.
    Timeout = 2,
    /// A descriptor was rejected by the datapath.
    DescriptorError = 3,
    /// The key vault reported an integrity failure.
    KeyVaultError = 4,
    /// The host transport failed.
    TransportError = 5,
    /// An internal invariant was violated.
    Internal = 6,
}

/// Whether a fault can be recovered without zeroizing key material.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FaultSeverity {
    /// The fault can be retried after software diagnosis.
    Recoverable = 0,
    /// The fault may expose key material; zeroize before recovery.
    Fatal = 1,
}

impl FaultKind {
    /// Returns the single-bit latch mask for this fault.
    pub const fn mask(self) -> u32 {
        match self {
            Self::BusError => 1 << 0,
            Self::Timeout => 1 << 1,
            Self::DescriptorError => 1 << 2,
            Self::KeyVaultError => 1 << 3,
            Self::TransportError => 1 << 4,
            Self::Internal => 1 << 5,
        }
    }

    /// Returns the conservative severity of this fault.
    pub const fn severity(self) -> FaultSeverity {
        match self {
            Self::Timeout | Self::DescriptorError => FaultSeverity::Recoverable,
            Self::BusError | Self::KeyVaultError | Self::TransportError | Self::Internal => {
                FaultSeverity::Fatal
            }
        }
    }
}

/// Sticky latch of every fault observed since the last maintenance reset.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FaultStatus {
    latched: u32,
}

impl FaultStatus {
    /// Creates an empty latch.
    pub const fn clear() -> Self {
        Self { latched: 0 }
    }

    /// Records a fault. The latch never clears implicitly.
    pub fn record(&mut self, kind: FaultKind) {
        self.latched |= kind.mask();
    }

    /// Returns `true` when any fault is latched.
    pub const fn is_faulted(&self) -> bool {
        self.latched != 0
    }

    /// Returns `true` when `kind` is latched.
    pub const fn contains(&self, kind: FaultKind) -> bool {
        self.latched & kind.mask() != 0
    }

    /// Returns the raw latch bits.
    pub const fn raw(&self) -> u32 {
        self.latched
    }

    /// Clears the latch.
    ///
    /// Call only after hardware reset and key zeroization have been confirmed;
    /// clearing a fault that is still present loses evidence.
    pub fn clear_after_maintenance(&mut self) {
        self.latched = 0;
    }
}

impl Default for FaultStatus {
    fn default() -> Self {
        Self::clear()
    }
}
