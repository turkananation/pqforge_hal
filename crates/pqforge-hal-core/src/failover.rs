//! Deterministic hardware-to-software failover state machine.
//!
//! ```text
//!             fault                          fault
//! Hardware ------------> Software -----------------------> Failed
//!    ^                      |                                |
//!    |   healthy probes +   |                                |
//!    +--- try_recover ------+                                |
//!    |                                                       |
//!    +------------- reset_after_maintenance ------------------+
//! ```
//!
//! Every transition is explicit and every rejected transition returns a typed
//! error. Recovery never happens while a fault is still latched.

use pqforge_hal_regs::{Error, Result};

use crate::fault::{FaultKind, FaultSeverity, FaultStatus};
use crate::policy::{FailoverPolicy, ZeroizePolicy};

const DETAIL_ALREADY_HARDWARE: u32 = 0x0601;
const DETAIL_FAILED: u32 = 0x0602;
const DETAIL_NOT_HEALTHY: u32 = 0x0603;
const DETAIL_FAULT_LATCHED: u32 = 0x0604;
const DETAIL_NOT_FAILED: u32 = 0x0605;

/// Current execution mode.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailoverState {
    /// The hardware accelerator is the active backend.
    Hardware = 0,
    /// Software fallback is the active backend.
    Software = 1,
    /// Both backends are unavailable; operator intervention is required.
    Failed = 2,
}

/// What the last failover operation did.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailoverAction {
    /// The state did not change.
    None = 0,
    /// Hardware was retired in favour of software.
    FailoverToSoftware = 1,
    /// Software was retired in favour of verified hardware.
    RecoverHardware = 2,
    /// The machine latched the failed state.
    LatchFailed = 3,
}

/// Outcome of one failover operation.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FailoverEvent {
    action: FailoverAction,
    state: FailoverState,
    zeroize: bool,
    reserved: u8,
}

impl FailoverEvent {
    const fn new(action: FailoverAction, state: FailoverState, zeroize: bool) -> Self {
        Self {
            action,
            state,
            zeroize,
            reserved: 0,
        }
    }

    /// Returns the action that was taken.
    pub const fn action(&self) -> FailoverAction {
        self.action
    }

    /// Returns the resulting state.
    pub const fn state(&self) -> FailoverState {
        self.state
    }

    /// Returns `true` when the caller must strobe key-vault zeroization.
    pub const fn zeroize(&self) -> bool {
        self.zeroize
    }
}

/// Failover state machine driven by faults and health probes.
#[derive(Clone, Copy, Debug)]
pub struct FailoverMachine {
    policy: FailoverPolicy,
    state: FailoverState,
    fault_count: u8,
    recovery_credits: u8,
    faults: FaultStatus,
}

impl FailoverMachine {
    /// Creates a machine in the hardware state.
    pub const fn new(policy: FailoverPolicy) -> Self {
        Self {
            policy,
            state: FailoverState::Hardware,
            fault_count: 0,
            recovery_credits: 0,
            faults: FaultStatus::clear(),
        }
    }

    /// Returns the current state.
    pub const fn state(&self) -> FailoverState {
        self.state
    }

    /// Returns the active policy.
    pub const fn policy(&self) -> FailoverPolicy {
        self.policy
    }

    /// Returns the number of faults observed since the last recovery.
    pub const fn fault_count(&self) -> u8 {
        self.fault_count
    }

    /// Returns the consecutive healthy probes since the last fault.
    pub const fn recovery_credits(&self) -> u8 {
        self.recovery_credits
    }

    /// Returns the sticky fault latch.
    pub const fn fault_status(&self) -> FaultStatus {
        self.faults
    }

    /// Records a fault and advances the state machine.
    pub fn record_fault(&mut self, kind: FaultKind) -> FailoverEvent {
        self.faults.record(kind);
        self.recovery_credits = 0;
        self.fault_count = self.fault_count.saturating_add(1);
        let zeroize = self.zeroize_required(kind.severity());
        let action = match self.state {
            FailoverState::Hardware => {
                self.state = FailoverState::Software;
                FailoverAction::FailoverToSoftware
            }
            FailoverState::Software => {
                if self.fault_count >= self.policy.max_faults() {
                    self.state = FailoverState::Failed;
                    FailoverAction::LatchFailed
                } else {
                    FailoverAction::None
                }
            }
            FailoverState::Failed => FailoverAction::None,
        };
        FailoverEvent::new(action, self.state, zeroize)
    }

    fn zeroize_required(&self, severity: FaultSeverity) -> bool {
        match self.policy.zeroize_policy() {
            ZeroizePolicy::Never => false,
            ZeroizePolicy::OnFatalFault => matches!(severity, FaultSeverity::Fatal),
            ZeroizePolicy::Always => true,
        }
    }

    /// Records one successful hardware health probe.
    ///
    /// Outside the software state this is a no-op; recovery itself is gated by
    /// [`FailoverMachine::try_recover`].
    pub fn mark_hardware_healthy(&mut self) -> FailoverEvent {
        if matches!(self.state, FailoverState::Software) {
            self.recovery_credits = self
                .recovery_credits
                .saturating_add(1)
                .min(self.policy.recovery_credits());
        }
        FailoverEvent::new(FailoverAction::None, self.state, false)
    }

    /// Returns to hardware after enough healthy probes and a cleared fault
    /// latch.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorCode::InvalidState`] when the machine is already on
    /// hardware, is failed, has too few health credits, or still latches a
    /// fault.
    ///
    /// [`ErrorCode::InvalidState`]: pqforge_hal_regs::ErrorCode::InvalidState
    pub fn try_recover(&mut self) -> Result<FailoverEvent> {
        match self.state {
            FailoverState::Hardware => Err(Error::invalid_state(DETAIL_ALREADY_HARDWARE)),
            FailoverState::Failed => Err(Error::invalid_state(DETAIL_FAILED)),
            FailoverState::Software => {
                if self.recovery_credits < self.policy.recovery_credits() {
                    return Err(Error::invalid_state(DETAIL_NOT_HEALTHY));
                }
                if self.faults.is_faulted() {
                    return Err(Error::invalid_state(DETAIL_FAULT_LATCHED));
                }
                self.state = FailoverState::Hardware;
                self.fault_count = 0;
                self.recovery_credits = 0;
                Ok(FailoverEvent::new(
                    FailoverAction::RecoverHardware,
                    FailoverState::Hardware,
                    false,
                ))
            }
        }
    }

    /// Clears the fault latch after maintenance and returns the machine to
    /// hardware from the failed state.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorCode::InvalidState`] when the machine is not failed or
    /// still latches a fault.
    ///
    /// [`ErrorCode::InvalidState`]: pqforge_hal_regs::ErrorCode::InvalidState
    pub fn reset_after_maintenance(&mut self) -> Result<FailoverEvent> {
        if !matches!(self.state, FailoverState::Failed) {
            return Err(Error::invalid_state(DETAIL_NOT_FAILED));
        }
        if self.faults.is_faulted() {
            return Err(Error::invalid_state(DETAIL_FAULT_LATCHED));
        }
        self.state = FailoverState::Hardware;
        self.fault_count = 0;
        self.recovery_credits = 0;
        Ok(FailoverEvent::new(
            FailoverAction::RecoverHardware,
            FailoverState::Hardware,
            false,
        ))
    }

    /// Clears the sticky fault latch.
    ///
    /// Call only after hardware reset and zeroization have been confirmed.
    pub fn clear_faults_after_maintenance(&mut self) {
        self.faults.clear_after_maintenance();
    }
}

const _: () = assert!(core::mem::size_of::<FailoverEvent>() == 4);
const _: () = assert!(core::mem::offset_of!(FailoverEvent, zeroize) == 2);
