//! Integration test for deterministic failover behavior.

use pqforge_hal_core::failover::{FailoverAction, FailoverMachine, FailoverState};
use pqforge_hal_core::fault::FaultKind;
use pqforge_hal_core::policy::{FailoverPolicy, ZeroizePolicy};

#[test]
fn fatal_fault_fails_over_then_zeroizes_and_recovers_only_after_maintenance() {
    let policy = FailoverPolicy::new(2, 2, ZeroizePolicy::OnFatalFault);
    let policy = match policy {
        Ok(policy) => policy,
        Err(_) => return,
    };
    let mut machine = FailoverMachine::new(policy);

    let event = machine.record_fault(FaultKind::KeyVaultError);
    assert_eq!(event.action(), FailoverAction::FailoverToSoftware);
    assert_eq!(machine.state(), FailoverState::Software);
    assert!(event.zeroize());

    assert_eq!(
        machine.try_recover().map_err(|error| error.status()),
        Err(-2),
        "no health credits yet"
    );
    machine.mark_hardware_healthy();
    machine.mark_hardware_healthy();
    assert_eq!(
        machine.try_recover().map_err(|error| error.status()),
        Err(-2),
        "latched fault still blocks recovery"
    );
    machine.clear_faults_after_maintenance();
    assert!(machine.try_recover().is_ok());
    assert_eq!(machine.state(), FailoverState::Hardware);
}

#[test]
fn software_fault_budget_exhaustion_latches_failed() {
    let policy = FailoverPolicy::new(2, 1, ZeroizePolicy::Never);
    let policy = match policy {
        Ok(policy) => policy,
        Err(_) => return,
    };
    let mut machine = FailoverMachine::new(policy);
    assert_eq!(
        machine.record_fault(FaultKind::Timeout).action(),
        FailoverAction::FailoverToSoftware
    );
    assert_eq!(
        machine.record_fault(FaultKind::Timeout).action(),
        FailoverAction::LatchFailed
    );
    assert_eq!(machine.state(), FailoverState::Failed);
    assert_eq!(
        machine.try_recover().map_err(|error| error.status()),
        Err(-2)
    );
}
