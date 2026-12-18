//! Unit tests for the accelerator-control layer.

use zeroize::Zeroize;

use crate::accelerator::{
    AcceleratorStatus, Capabilities, FAMILY_ALL, FAMILY_ML_DSA, FAMILY_ML_KEM, PqcAccelerator,
};
use crate::descriptor::{Completion, Descriptor, FLAG_LAST, IoRange, MAX_OUTPUT_BYTES, Opcode};
use crate::error::{Error, ErrorCode, Result};
use crate::failover::{FailoverAction, FailoverMachine, FailoverState};
use crate::fault::{FaultKind, FaultStatus};
use crate::policy::{FailoverPolicy, ZeroizePolicy};
use crate::ring::DescriptorRing;
use crate::secret::SecretBytes;

fn range(offset: u32, len: u32) -> Result<IoRange> {
    IoRange::new(offset, len)
}

fn descriptor(sequence: u32) -> Result<Descriptor> {
    Descriptor::new(
        sequence,
        Opcode::Sha3_256,
        FLAG_LAST,
        range(0, 64)?,
        range(4096, 64)?,
        0,
    )
}

#[test]
fn io_ranges_validate_alignment_and_window_bounds() {
    assert!(range(0, 0).is_ok());
    assert_eq!(
        range(2, 4).map_err(|error| error.code()),
        Err(ErrorCode::InvalidArgument)
    );
    assert_eq!(
        range(0x8000, 4).map_err(|error| error.code()),
        Err(ErrorCode::OutOfRange)
    );
    assert_eq!(
        range(u32::MAX - 3, 4).map_err(|error| error.code()),
        Err(ErrorCode::OutOfRange)
    );
    assert_eq!(range(8, 4).map(|value| value.end()), Ok(Ok(12)));
}

#[test]
fn descriptors_roundtrip_through_words() -> Result<()> {
    let descriptor = descriptor(7)?;
    assert_eq!(descriptor.sequence(), 7);
    assert_eq!(descriptor.opcode(), Opcode::Sha3_256);
    assert_eq!(descriptor.flags(), FLAG_LAST);
    assert_eq!(descriptor.input_len(), 64);
    assert_eq!(descriptor.output_addr(), 4096);
    assert_eq!(Descriptor::from_words(descriptor.to_words())?, descriptor);
    Ok(())
}

#[test]
fn descriptors_reject_invalid_fields() -> Result<()> {
    let valid_range = range(0, 4)?;
    assert_eq!(
        Descriptor::new(1, Opcode::Sha3_256, 0b1000, valid_range, valid_range, 0)
            .map_err(|error| error.code()),
        Err(ErrorCode::InvalidArgument)
    );
    assert!(Descriptor::new(1, Opcode::Sha3_256, 0, valid_range, valid_range, 0).is_ok());
    assert_eq!(
        Opcode::from_raw(999).map_err(|error| error.code()),
        Err(ErrorCode::Unsupported)
    );

    let mut words = descriptor(1)?.to_words();
    if let Some(reserved) = words.get_mut(7) {
        *reserved = 1;
    }
    assert_eq!(
        Descriptor::from_words(words).map_err(|error| error.code()),
        Err(ErrorCode::InvalidArgument)
    );
    Ok(())
}

#[test]
fn completions_roundtrip_and_validate() -> Result<()> {
    let success = Completion::success(3, 32)?;
    assert_eq!(success.to_words(), [3, 0, 32, 0]);
    assert!(success.succeeded());
    assert_eq!(Completion::from_words(success.to_words())?, success);

    let failure = Completion::failure(4, Error::unsupported(9));
    assert!(!failure.succeeded());
    assert_eq!(failure.output_len(), 0);
    assert_eq!(Completion::from_words(failure.to_words())?, failure);

    assert!(Completion::success(1, MAX_OUTPUT_BYTES + 1).is_err());
    assert_eq!(
        Completion::from_words([1, 0, MAX_OUTPUT_BYTES + 1, 0]).map_err(|error| error.code()),
        Err(ErrorCode::OutOfRange)
    );
    assert_eq!(
        Completion::from_words([1, 0, 0, 1]).map_err(|error| error.code()),
        Err(ErrorCode::InvalidArgument)
    );
    Ok(())
}

#[test]
fn capabilities_validate_abi_families_limits_and_depth() -> Result<()> {
    let capabilities = Capabilities::new(1, FAMILY_ML_KEM | FAMILY_ML_DSA, 1024, 2048, 8)?;
    assert_eq!(capabilities.abi_version(), 1);
    assert_eq!(capabilities.family_mask(), FAMILY_ML_KEM | FAMILY_ML_DSA);

    assert_eq!(
        Capabilities::new(2, FAMILY_ALL, 1024, 1024, 8).map_err(|error| error.code()),
        Err(ErrorCode::Unsupported)
    );
    assert_eq!(
        Capabilities::new(1, 0, 1024, 1024, 8).map_err(|error| error.code()),
        Err(ErrorCode::InvalidArgument)
    );
    assert_eq!(
        Capabilities::new(1, FAMILY_ALL, 0, 1024, 8).map_err(|error| error.code()),
        Err(ErrorCode::OutOfRange)
    );
    assert_eq!(
        Capabilities::new(1, FAMILY_ALL, 1024, 1024, 0).map_err(|error| error.code()),
        Err(ErrorCode::InvalidArgument)
    );
    Ok(())
}

#[test]
fn ring_is_fifo_and_bounded() -> Result<()> {
    let ring: DescriptorRing<4> = DescriptorRing::new();
    assert!(ring.is_empty());
    assert_eq!(ring.capacity(), 3);

    for sequence in 1..=3 {
        assert_eq!(ring.push(descriptor(sequence)?), Ok(()));
    }
    assert!(ring.is_full());
    assert_eq!(ring.len(), 3);
    assert_eq!(
        ring.push(descriptor(4)?).map_err(|error| error.code()),
        Err(ErrorCode::InvalidState)
    );

    for sequence in 1..=3 {
        assert_eq!(ring.pop().map(|value| value.sequence()), Ok(sequence));
    }
    assert!(ring.is_empty());
    assert_eq!(
        ring.pop().map(|_| ()).map_err(|error| error.code()),
        Err(ErrorCode::InvalidState)
    );
    Ok(())
}

#[test]
fn ring_wraps_and_rejects_sequence_gaps() -> Result<()> {
    let ring: DescriptorRing<3> = DescriptorRing::new();
    assert_eq!(
        ring.push(descriptor(2)?).map_err(|error| error.code()),
        Err(ErrorCode::InvalidArgument)
    );
    assert_eq!(ring.push(descriptor(1)?), Ok(()));
    assert_eq!(ring.push(descriptor(2)?), Ok(()));
    assert_eq!(ring.pop().map(|value| value.sequence()), Ok(1));
    assert_eq!(ring.pop().map(|value| value.sequence()), Ok(2));
    assert_eq!(ring.push(descriptor(3)?), Ok(()));
    assert_eq!(ring.pop().map(|value| value.sequence()), Ok(3));
    Ok(())
}

#[test]
fn fault_latch_is_sticky_until_maintenance() {
    let mut faults = FaultStatus::clear();
    assert!(!faults.is_faulted());
    faults.record(FaultKind::Timeout);
    faults.record(FaultKind::KeyVaultError);
    assert!(faults.is_faulted());
    assert!(faults.contains(FaultKind::Timeout));
    assert!(faults.contains(FaultKind::KeyVaultError));
    assert!(!faults.contains(FaultKind::BusError));
    faults.clear_after_maintenance();
    assert!(!faults.is_faulted());
}

#[test]
fn failover_rejects_invalid_policy() {
    assert!(FailoverPolicy::new(0, 1, ZeroizePolicy::Never).is_err());
    assert!(FailoverPolicy::new(1, 0, ZeroizePolicy::Never).is_err());
    assert_eq!(FailoverPolicy::default().max_faults(), 2);
}

#[test]
fn failover_walks_hardware_software_failed_and_back() {
    let mut machine = FailoverMachine::new(FailoverPolicy::balanced());
    assert_eq!(machine.state(), FailoverState::Hardware);

    let event = machine.record_fault(FaultKind::BusError);
    assert_eq!(event.action(), FailoverAction::FailoverToSoftware);
    assert_eq!(event.state(), FailoverState::Software);
    assert!(event.zeroize(), "fatal faults must request zeroization");
    assert_eq!(machine.fault_count(), 1);

    assert_eq!(
        machine.mark_hardware_healthy().action(),
        FailoverAction::None
    );
    assert_eq!(
        machine.mark_hardware_healthy().action(),
        FailoverAction::None
    );
    assert_eq!(machine.recovery_credits(), 2);
    assert_eq!(
        machine.try_recover().map_err(|error| error.code()),
        Err(ErrorCode::InvalidState),
        "a latched fault must block recovery"
    );

    machine.clear_faults_after_maintenance();
    assert_eq!(
        machine.try_recover().map(|event| event.action()),
        Ok(FailoverAction::RecoverHardware)
    );
    assert_eq!(machine.state(), FailoverState::Hardware);
    assert_eq!(machine.fault_count(), 0);

    let event = machine.record_fault(FaultKind::Timeout);
    assert!(
        !event.zeroize(),
        "recoverable faults do not zeroize by default"
    );
    let event = machine.record_fault(FaultKind::DescriptorError);
    assert_eq!(event.action(), FailoverAction::LatchFailed);
    assert_eq!(machine.state(), FailoverState::Failed);

    assert_eq!(
        machine.try_recover().map_err(|error| error.code()),
        Err(ErrorCode::InvalidState)
    );
    assert_eq!(
        machine
            .reset_after_maintenance()
            .map_err(|error| error.code()),
        Err(ErrorCode::InvalidState),
        "reset requires a cleared fault latch"
    );
    machine.clear_faults_after_maintenance();
    assert!(machine.reset_after_maintenance().is_ok());
    assert_eq!(machine.state(), FailoverState::Hardware);
}

#[test]
fn zeroize_policy_controls_fault_response() {
    let always = FailoverPolicy::new(2, 2, ZeroizePolicy::Always);
    if let Ok(policy) = always {
        let mut machine = FailoverMachine::new(policy);
        assert!(machine.record_fault(FaultKind::Timeout).zeroize());
    }

    let never = FailoverPolicy::new(2, 2, ZeroizePolicy::Never);
    if let Ok(policy) = never {
        let mut machine = FailoverMachine::new(policy);
        assert!(!machine.record_fault(FaultKind::KeyVaultError).zeroize());
    }
}

#[test]
fn secrets_compare_in_constant_time_and_redact_debug() {
    let first = SecretBytes::from_array([1_u8, 2, 3, 4]);
    let same = SecretBytes::from_array([1_u8, 2, 3, 4]);
    let different = SecretBytes::from_array([1_u8, 2, 3, 5]);
    assert_eq!(first, same);
    assert_ne!(first, different);
    assert!(bool::from(first.ct_eq(&same)));
    assert!(!bool::from(first.ct_eq(&different)));
    let rendered = std::format!("{first:?}");
    assert!(rendered.contains("REDACTED"));
    assert!(!rendered.contains('1'));

    let mut secret = SecretBytes::from_array([9_u8; 16]);
    Zeroize::zeroize(&mut secret);
    assert!(secret.as_slice().iter().all(|byte| *byte == 0));
}

/// A minimal in-memory accelerator used to exercise the trait contract.
struct LoopbackAccelerator {
    capabilities: Capabilities,
    status: AcceleratorStatus,
}

impl PqcAccelerator for LoopbackAccelerator {
    fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    fn status(&self) -> AcceleratorStatus {
        self.status
    }

    fn submit(&mut self, descriptor: &Descriptor) -> Result<Completion> {
        descriptor.validate()?;
        Completion::success(descriptor.sequence(), descriptor.output_len())
    }

    fn zeroize(&mut self) -> Result<()> {
        self.status = AcceleratorStatus::Ready;
        Ok(())
    }
}

#[test]
fn accelerator_trait_is_object_safe_and_enforces_validation() -> Result<()> {
    let capabilities = Capabilities::new(1, FAMILY_ALL, 1024, 1024, 8)?;
    let mut accelerator = LoopbackAccelerator {
        capabilities,
        status: AcceleratorStatus::Ready,
    };
    let dynamic: &mut dyn PqcAccelerator = &mut accelerator;
    assert_eq!(
        dynamic
            .submit(&descriptor(1)?)
            .map(|value| value.sequence()),
        Ok(1)
    );
    assert_eq!(dynamic.zeroize(), Ok(()));
    Ok(())
}
