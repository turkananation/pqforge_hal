//! C ABI roundtrip tests, including stale-handle and pointer validation.

use pqforge_hal_ffi::error::PQFORGE_INVALID_ARGUMENT;
use pqforge_hal_ffi::ffi::{
    pqforge_accelerator_capabilities, pqforge_accelerator_create, pqforge_accelerator_destroy,
    pqforge_accelerator_ring_len, pqforge_accelerator_ring_pop, pqforge_accelerator_ring_push,
    pqforge_accelerator_shared_io_read, pqforge_accelerator_shared_io_write,
    pqforge_accelerator_status, pqforge_accelerator_submit, pqforge_accelerator_zeroize,
    pqforge_hal_abi_version,
};
use pqforge_hal_ffi::types::{
    PQFORGE_ABI_VERSION, PQFORGE_ACCELERATOR_READY, PqforgeAccelerator, PqforgeCapabilities,
    PqforgeCompletion, PqforgeDescriptor,
};

fn create() -> PqforgeAccelerator {
    let mut handle: PqforgeAccelerator = 0;
    // SAFETY: `handle` is a live stack value valid for one write.
    let error = unsafe { pqforge_accelerator_create(&mut handle) };
    assert!(error.is_ok());
    handle
}

fn descriptor(sequence: u32) -> PqforgeDescriptor {
    PqforgeDescriptor {
        sequence,
        opcode: 16,
        flags: 1,
        input_len: 4,
        output_len: 4,
        input_addr: 0,
        output_addr: 64,
        key_handle: 0,
        reserved: 0,
    }
}

#[test]
fn abi_version_matches_the_header_contract() {
    assert_eq!(pqforge_hal_abi_version(), PQFORGE_ABI_VERSION);
}

#[test]
fn create_submit_destroy_roundtrip_rejects_stale_handles() {
    let handle = create();
    assert_ne!(handle, 0);

    let mut completion = PqforgeCompletion {
        sequence: 0,
        status: 1,
        output_len: 0,
        reserved: 1,
    };
    let request = descriptor(1);
    // SAFETY: the handle is live and both pointers reference live stack values.
    let error = unsafe { pqforge_accelerator_submit(handle, &request, &mut completion) };
    assert!(error.is_ok());
    assert_eq!(completion.sequence, 1);
    assert_eq!(completion.status, 0);
    assert_eq!(completion.reserved, 0);

    assert!(pqforge_accelerator_destroy(handle).is_ok());
    assert_eq!(
        pqforge_accelerator_destroy(handle).code,
        PQFORGE_INVALID_ARGUMENT
    );
    assert_eq!(
        pqforge_accelerator_zeroize(handle).code,
        PQFORGE_INVALID_ARGUMENT
    );

    let replacement = create();
    assert_ne!(replacement, handle, "generation must change on slot reuse");
    assert!(pqforge_accelerator_destroy(replacement).is_ok());
}

#[test]
fn null_pointers_are_rejected_without_dereferencing() {
    let mut handle: PqforgeAccelerator = 0;
    // SAFETY: null is explicitly part of the tested contract.
    let error = unsafe { pqforge_accelerator_create(core::ptr::null_mut()) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);

    // SAFETY: null pointers are explicitly part of the tested contract.
    let error = unsafe { pqforge_accelerator_submit(0, core::ptr::null(), core::ptr::null_mut()) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);

    // SAFETY: `handle` is a live stack value valid for one write.
    let error = unsafe { pqforge_accelerator_create(&mut handle) };
    assert!(error.is_ok());
    assert!(pqforge_accelerator_destroy(handle).is_ok());
}

#[test]
fn capabilities_and_status_reflect_the_simulated_backend() {
    let handle = create();
    let mut capabilities = PqforgeCapabilities {
        abi_version: 0,
        family_mask: 0,
        max_input_bytes: 0,
        max_output_bytes: 0,
        ring_depth: 0,
        reserved: 1,
    };
    // SAFETY: `capabilities` is a live stack value valid for one write.
    let error = unsafe { pqforge_accelerator_capabilities(handle, &mut capabilities) };
    assert!(error.is_ok());
    assert_eq!(capabilities.abi_version, 1);
    assert_ne!(capabilities.family_mask, 0);
    assert_eq!(capabilities.reserved, 0);

    let mut status = 9_u8;
    // SAFETY: `status` is a live stack value valid for one write.
    let error = unsafe { pqforge_accelerator_status(handle, &mut status) };
    assert!(error.is_ok());
    assert_eq!(status, PQFORGE_ACCELERATOR_READY);

    assert!(pqforge_accelerator_destroy(handle).is_ok());
}

#[test]
fn ring_push_pop_and_length_are_consistent() {
    let handle = create();

    let mut length = 9_u32;
    // SAFETY: `length` is a live stack value valid for one write.
    let error = unsafe { pqforge_accelerator_ring_len(handle, &mut length) };
    assert!(error.is_ok());
    assert_eq!(length, 0);

    let request = descriptor(1);
    // SAFETY: the handle is live and `request` is valid for one read.
    let error = unsafe { pqforge_accelerator_ring_push(handle, &request) };
    assert!(error.is_ok());

    // SAFETY: `length` is a live stack value valid for one write.
    let error = unsafe { pqforge_accelerator_ring_len(handle, &mut length) };
    assert!(error.is_ok());
    assert_eq!(length, 1);

    let mut completion = PqforgeCompletion {
        sequence: 0,
        status: 1,
        output_len: 0,
        reserved: 1,
    };
    // SAFETY: `completion` is a live stack value valid for one write.
    let error = unsafe { pqforge_accelerator_ring_pop(handle, &mut completion) };
    assert!(error.is_ok());
    assert_eq!(completion.sequence, 1);
    assert_eq!(completion.status, 0);

    // SAFETY: `length` is a live stack value valid for one write.
    let error = unsafe { pqforge_accelerator_ring_len(handle, &mut length) };
    assert!(error.is_ok());
    assert_eq!(length, 0);

    assert!(pqforge_accelerator_destroy(handle).is_ok());
}

#[test]
fn shared_io_roundtrips_through_the_c_abi() {
    let handle = create();
    let input = [0xA5_u8, 0x5A, 0x00, 0xFF];

    // SAFETY: the handle is live and `input` is valid for four readable bytes.
    let error = unsafe {
        pqforge_accelerator_shared_io_write(handle, 0, input.as_ptr(), input.len() as u32)
    };
    assert!(error.is_ok());

    let mut output = [0_u8; 4];
    // SAFETY: `output` is valid for four writable bytes.
    let error = unsafe {
        pqforge_accelerator_shared_io_read(handle, 0, output.as_mut_ptr(), output.len() as u32)
    };
    assert!(error.is_ok());
    assert_eq!(output, input);

    // SAFETY: a null data pointer with a non-zero length must be rejected
    // without dereferencing.
    let error = unsafe { pqforge_accelerator_shared_io_write(handle, 0, core::ptr::null(), 4) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);

    assert!(pqforge_accelerator_destroy(handle).is_ok());
}
