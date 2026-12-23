//! OTP and secure-element C ABI tests: one-way burns, claim/enable, domain
//! ranges, monotonic counters, the rollback latch, and pointer/handle checks.

use pqforge_hal_ffi::error::{
    PQFORGE_INVALID_ARGUMENT, PQFORGE_INVALID_STATE, PQFORGE_OUT_OF_RANGE, PqforgeError,
};
use pqforge_hal_ffi::ffi::{
    pqforge_accelerator_create, pqforge_accelerator_destroy, pqforge_otp_burn, pqforge_otp_read,
    pqforge_se_counter_advance, pqforge_se_counter_read, pqforge_se_set_otp_floor,
    pqforge_se_status,
};
use pqforge_hal_ffi::types::{
    PQFORGE_OTP_WORDS, PQFORGE_SE_DOMAIN_COUNT, PQFORGE_SE_STATUS_READY,
    PQFORGE_SE_STATUS_ROLLBACK_LATCHED, PqforgeAccelerator,
};

const CLAIM_WORD: u32 = 256;
const ENABLE_WORD: u32 = 257;
const POOL_REGION: u32 = 9;
const POOL_WORD: u32 = 300;

fn create() -> PqforgeAccelerator {
    let mut handle: PqforgeAccelerator = 0;
    // SAFETY: `handle` is a live stack value valid for one write.
    let error = unsafe { pqforge_accelerator_create(&mut handle) };
    assert!(error.is_ok());
    handle
}

fn burn(handle: PqforgeAccelerator, word: u32, value: u32) -> PqforgeError {
    // SAFETY: the handle is live for the duration of the calling test.
    unsafe { pqforge_otp_burn(handle, word, value) }
}

fn set_floor(handle: PqforgeAccelerator, domain: u8, floor: u32) -> PqforgeError {
    // SAFETY: the handle is live for the duration of the calling test.
    unsafe { pqforge_se_set_otp_floor(handle, domain, floor) }
}

fn claim_and_enable(handle: PqforgeAccelerator) {
    let bit = 1_u32 << POOL_REGION;
    assert!(burn(handle, CLAIM_WORD, bit).is_ok());
    assert!(burn(handle, ENABLE_WORD, bit).is_ok());
}

fn read(handle: PqforgeAccelerator, word: u32) -> u32 {
    let mut value = u32::MAX;
    // SAFETY: `value` is a live stack value valid for one write.
    let error = unsafe { pqforge_otp_read(handle, word, &mut value) };
    assert!(error.is_ok());
    value
}

#[test]
fn otp_burn_is_one_way_and_readable_back() {
    let handle = create();
    assert_eq!(read(handle, POOL_WORD), 0);
    claim_and_enable(handle);

    assert!(burn(handle, POOL_WORD, 0xA5).is_ok());
    assert_eq!(read(handle, POOL_WORD), 0xA5);
    assert!(burn(handle, POOL_WORD, 0x1A5).is_ok());
    assert_eq!(read(handle, POOL_WORD), 0x1A5);

    let error = burn(handle, POOL_WORD, 0x0A5);
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);
    assert_eq!(
        read(handle, POOL_WORD),
        0x1A5,
        "a refused burn changes nothing"
    );

    assert!(pqforge_accelerator_destroy(handle).is_ok());
}

#[test]
fn otp_burn_requires_a_claimed_and_enabled_region() {
    let handle = create();
    assert_eq!(burn(handle, POOL_WORD, 1).code, PQFORGE_INVALID_STATE);
    assert!(burn(handle, CLAIM_WORD, 1 << POOL_REGION).is_ok());
    assert_eq!(burn(handle, POOL_WORD, 1).code, PQFORGE_INVALID_STATE);
    assert!(burn(handle, ENABLE_WORD, 1 << POOL_REGION).is_ok());
    assert!(burn(handle, POOL_WORD, 1).is_ok());
    assert_eq!(read(handle, POOL_WORD), 1);
    assert!(pqforge_accelerator_destroy(handle).is_ok());
}

#[test]
fn otp_rejects_null_out_bad_handles_and_out_of_range_words() {
    let handle = create();
    // SAFETY: null is explicitly part of the tested contract.
    let error = unsafe { pqforge_otp_read(handle, 0, core::ptr::null_mut()) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);

    let mut value = 0_u32;
    // SAFETY: `value` is a live stack value valid for one write.
    let error = unsafe { pqforge_otp_read(handle, PQFORGE_OTP_WORDS, &mut value) };
    assert_eq!(error.code, PQFORGE_OUT_OF_RANGE);
    assert_eq!(
        burn(handle, PQFORGE_OTP_WORDS, 1).code,
        PQFORGE_OUT_OF_RANGE
    );

    assert!(pqforge_accelerator_destroy(handle).is_ok());
    // SAFETY: `value` is a live stack value valid for one write.
    let error = unsafe { pqforge_otp_read(handle, 0, &mut value) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);
    assert_eq!(burn(handle, 0, 1).code, PQFORGE_INVALID_ARGUMENT);
}

#[test]
fn se_counters_read_and_advance_monotonically() {
    let handle = create();
    let mut counter = u32::MAX;
    // SAFETY: `counter` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_read(handle, 0, &mut counter) };
    assert!(error.is_ok());
    assert_eq!(counter, 0);

    // SAFETY: `counter` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_advance(handle, 0, 7, &mut counter) };
    assert!(error.is_ok());
    assert_eq!(counter, 7);

    // SAFETY: `counter` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_read(handle, 0, &mut counter) };
    assert!(error.is_ok());
    assert_eq!(counter, 7);

    // A decrease latches: the counter never goes back and later ops fail.
    // SAFETY: `counter` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_advance(handle, 0, 6, &mut counter) };
    assert_eq!(error.code, PQFORGE_INVALID_STATE);
    // SAFETY: `counter` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_read(handle, 0, &mut counter) };
    assert_eq!(error.code, PQFORGE_INVALID_STATE);
    // SAFETY: `counter` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_advance(handle, 0, 8, &mut counter) };
    assert_eq!(error.code, PQFORGE_INVALID_STATE);

    let mut status = 0_u8;
    // SAFETY: `status` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_status(handle, &mut status) };
    assert!(error.is_ok());
    assert_eq!(
        status & PQFORGE_SE_STATUS_ROLLBACK_LATCHED,
        PQFORGE_SE_STATUS_ROLLBACK_LATCHED
    );
    assert_eq!(status & PQFORGE_SE_STATUS_READY, 0);
    assert!(pqforge_accelerator_destroy(handle).is_ok());
}

#[test]
fn se_domains_are_below_the_register_contract_limit() {
    let handle = create();
    let mut value = 0_u32;
    let domain = PQFORGE_SE_DOMAIN_COUNT;
    // SAFETY: `value` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_read(handle, domain, &mut value) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);
    // SAFETY: `value` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_advance(handle, domain, 1, &mut value) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);
    assert_eq!(set_floor(handle, domain, 1).code, PQFORGE_INVALID_ARGUMENT);
    assert!(pqforge_accelerator_destroy(handle).is_ok());
}

#[test]
fn se_otp_floor_is_one_way_and_latches_a_rollback() {
    let handle = create();
    assert!(set_floor(handle, 1, 3).is_ok());
    assert_eq!(set_floor(handle, 1, 2).code, PQFORGE_INVALID_STATE);

    let mut counter = 0_u32;
    // SAFETY: `counter` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_read(handle, 1, &mut counter) };
    assert_eq!(error.code, PQFORGE_INVALID_STATE);
    assert_eq!(
        set_floor(handle, 1, 4).code,
        PQFORGE_INVALID_STATE,
        "a latched SE fails closed"
    );

    let mut status = 0_u8;
    // SAFETY: `status` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_status(handle, &mut status) };
    assert!(error.is_ok());
    assert_eq!(
        status & PQFORGE_SE_STATUS_ROLLBACK_LATCHED,
        PQFORGE_SE_STATUS_ROLLBACK_LATCHED
    );
    assert!(pqforge_accelerator_destroy(handle).is_ok());
}

#[test]
fn se_floor_at_the_counter_is_accepted() {
    let handle = create();
    let mut counter = 0_u32;
    // SAFETY: `counter` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_advance(handle, 2, 5, &mut counter) };
    assert!(error.is_ok());
    assert!(set_floor(handle, 2, 5).is_ok());
    // SAFETY: `counter` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_read(handle, 2, &mut counter) };
    assert!(error.is_ok());
    assert_eq!(counter, 5);
    assert_eq!(set_floor(handle, 2, 4).code, PQFORGE_INVALID_STATE);
    assert!(pqforge_accelerator_destroy(handle).is_ok());
}

#[test]
fn se_rejects_null_outputs_and_stale_handles() {
    let handle = create();
    // SAFETY: null pointers are explicitly part of the tested contract.
    let error = unsafe { pqforge_se_counter_read(handle, 0, core::ptr::null_mut()) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);
    // SAFETY: null pointers are explicitly part of the tested contract.
    let error = unsafe { pqforge_se_counter_advance(handle, 0, 1, core::ptr::null_mut()) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);
    // SAFETY: null pointers are explicitly part of the tested contract.
    let error = unsafe { pqforge_se_status(handle, core::ptr::null_mut()) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);

    assert!(pqforge_accelerator_destroy(handle).is_ok());
    let mut counter = 0_u32;
    let mut status = 0_u8;
    // SAFETY: `counter` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_read(handle, 0, &mut counter) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);
    // SAFETY: `counter` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_counter_advance(handle, 0, 1, &mut counter) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);
    assert_eq!(set_floor(handle, 0, 1).code, PQFORGE_INVALID_ARGUMENT);
    // SAFETY: `status` is a live stack value valid for one write.
    let error = unsafe { pqforge_se_status(handle, &mut status) };
    assert_eq!(error.code, PQFORGE_INVALID_ARGUMENT);
}
