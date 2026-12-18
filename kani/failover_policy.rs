//! Kani harnesses for the hybrid failover policy.

use crate::failover::{FailoverAction, FailoverMachine, FailoverState};
use crate::fault::{FaultKind, FaultSeverity};
use crate::policy::FailoverPolicy;

fn any_fault() -> FaultKind {
    match kani::any::<u8>() % 6 {
        0 => FaultKind::BusError,
        1 => FaultKind::Timeout,
        2 => FaultKind::DescriptorError,
        3 => FaultKind::KeyVaultError,
        4 => FaultKind::TransportError,
        _ => FaultKind::Internal,
    }
}

#[kani::proof]
fn fatal_faults_follow_the_zeroize_policy() {
    let mut machine = FailoverMachine::new(FailoverPolicy::balanced());
    let kind = any_fault();
    let event = machine.record_fault(kind);
    match kind.severity() {
        FaultSeverity::Fatal => assert!(event.zeroize()),
        FaultSeverity::Recoverable => assert!(!event.zeroize()),
    }
}

#[kani::proof]
#[kani::unwind(4)]
fn failed_state_is_absorbing() {
    let mut machine = FailoverMachine::new(FailoverPolicy::balanced());
    let _ = machine.record_fault(FaultKind::BusError);
    let _ = machine.record_fault(FaultKind::Internal);
    assert!(machine.state() == FailoverState::Failed);

    let event = machine.record_fault(any_fault());
    assert!(machine.state() == FailoverState::Failed);
    assert!(event.action() == FailoverAction::None);
}

#[kani::proof]
#[kani::unwind(6)]
fn recovery_succeeds_only_with_credits_and_cleared_faults() {
    let mut machine = FailoverMachine::new(FailoverPolicy::balanced());
    let _ = machine.record_fault(FaultKind::Timeout);
    assert!(machine.state() == FailoverState::Software);

    for _ in 0..2 {
        if kani::any::<bool>() {
            machine.mark_hardware_healthy();
        }
    }
    if kani::any::<bool>() {
        machine.clear_faults_after_maintenance();
    }

    let credits = machine.recovery_credits();
    let latched = machine.fault_status().is_faulted();
    if machine.try_recover().is_ok() {
        assert!(credits >= machine.policy().recovery_credits());
        assert!(!latched);
        assert!(machine.state() == FailoverState::Hardware);
    }
}
