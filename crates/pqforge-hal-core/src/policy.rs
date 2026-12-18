//! Hybrid failover policy.

use pqforge_hal_regs::{Error, Result};

const DETAIL_MAX_FAULTS: u32 = 0x0501;
const DETAIL_RECOVERY_CREDITS: u32 = 0x0502;

/// When the runtime should strobe key-vault zeroization.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ZeroizePolicy {
    /// Never zeroize automatically; an operator must request it.
    Never = 0,
    /// Zeroize when a fatal-severity fault is observed.
    OnFatalFault = 1,
    /// Zeroize on every fault.
    Always = 2,
}

/// Deterministic policy for the hardware-to-software failover machine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FailoverPolicy {
    max_faults: u8,
    recovery_credits: u8,
    zeroize: ZeroizePolicy,
}

impl FailoverPolicy {
    /// Creates a policy.
    ///
    /// # Errors
    ///
    /// Rejects a zero fault budget or a zero recovery threshold.
    pub const fn new(max_faults: u8, recovery_credits: u8, zeroize: ZeroizePolicy) -> Result<Self> {
        if max_faults == 0 {
            return Err(Error::invalid_argument(DETAIL_MAX_FAULTS));
        }
        if recovery_credits == 0 {
            return Err(Error::invalid_argument(DETAIL_RECOVERY_CREDITS));
        }
        Ok(Self {
            max_faults,
            recovery_credits,
            zeroize,
        })
    }

    /// Returns the default conservative policy: two faults, two healthy
    /// probes, zeroize on fatal faults.
    pub const fn balanced() -> Self {
        Self {
            max_faults: 2,
            recovery_credits: 2,
            zeroize: ZeroizePolicy::OnFatalFault,
        }
    }

    /// Returns the fault budget before the accelerator is marked failed.
    pub const fn max_faults(&self) -> u8 {
        self.max_faults
    }

    /// Returns the consecutive healthy probes required to retry hardware.
    pub const fn recovery_credits(&self) -> u8 {
        self.recovery_credits
    }

    /// Returns the zeroization policy.
    pub const fn zeroize_policy(&self) -> ZeroizePolicy {
        self.zeroize
    }
}

impl Default for FailoverPolicy {
    fn default() -> Self {
        Self::balanced()
    }
}
