//! Kani harnesses for the descriptor ring.

use crate::descriptor::{Descriptor, FLAG_LAST, IoRange, Opcode};
use crate::ring::DescriptorRing;

fn valid_descriptor(sequence: u32) -> Option<Descriptor> {
    let input = IoRange::new(0, 4).ok()?;
    let output = IoRange::new(4096, 4).ok()?;
    Descriptor::new(sequence, Opcode::Sha3_256, FLAG_LAST, input, output, 0).ok()
}

#[kani::proof]
#[kani::unwind(12)]
fn ring_never_exceeds_capacity_and_keeps_order() {
    let ring: DescriptorRing<4> = DescriptorRing::new();
    let mut next_sequence = 1_u32;
    let mut last_popped = 0_u32;
    for _ in 0..6 {
        let do_push: bool = kani::any();
        if do_push {
            if let Some(descriptor) = valid_descriptor(next_sequence) {
                if ring.push(descriptor).is_ok() {
                    next_sequence = next_sequence.wrapping_add(1);
                }
            }
        } else if let Ok(descriptor) = ring.pop() {
            assert!(descriptor.sequence() == last_popped + 1);
            last_popped = descriptor.sequence();
        }
        assert!(ring.len() <= ring.capacity());
    }
}

#[kani::proof]
#[kani::unwind(12)]
fn filled_ring_reports_full_and_pops_fifo() {
    let ring: DescriptorRing<4> = DescriptorRing::new();
    for sequence in 1..=3 {
        if let Some(descriptor) = valid_descriptor(sequence) {
            assert!(ring.push(descriptor).is_ok());
        }
    }
    assert!(ring.is_full());
    if let Some(descriptor) = valid_descriptor(4) {
        assert!(ring.push(descriptor).is_err());
    }
    for sequence in 1..=3 {
        match ring.pop() {
            Ok(descriptor) => assert!(descriptor.sequence() == sequence),
            Err(_) => assert!(false),
        }
    }
    assert!(ring.is_empty());
    assert!(ring.pop().is_err());
}
