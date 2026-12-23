//! C ABI entry points.
//!
//! Every raw-pointer entry point is `unsafe` on the Rust side and documents
//! its pointer contract. Each `unsafe` block performs exactly one operation.

use pqforge_hal_core::accelerator::PqcAccelerator;
use pqforge_hal_regs::Result;

use crate::error::{DETAIL_NULL_POINTER, DETAIL_SLICE_LENGTH, PqforgeError};
use crate::handle::{self, with_entry};
use crate::types::{
    PQFORGE_ABI_VERSION, PqforgeAccelerator, PqforgeCapabilities, PqforgeCompletion,
    PqforgeDescriptor,
};

fn to_c(result: Result<()>) -> PqforgeError {
    match result {
        Ok(()) => PqforgeError::OK,
        Err(error) => PqforgeError::from_error(error),
    }
}

/// # Safety
///
/// `out` must be non-null and valid for writing one `T`.
unsafe fn write_result<T>(result: Result<T>, out: *mut T) -> PqforgeError {
    match result {
        Ok(value) => {
            // SAFETY: the caller guarantees that `out` is valid for one write.
            unsafe { out.write(value) };
            PqforgeError::OK
        }
        Err(error) => PqforgeError::from_error(error),
    }
}

fn length_from_u32(len: u32) -> Result<usize> {
    usize::try_from(len).map_err(|_| pqforge_hal_regs::Error::invalid_argument(DETAIL_SLICE_LENGTH))
}

/// Returns the ABI version implemented by this library.
#[unsafe(no_mangle)]
pub extern "C" fn pqforge_hal_abi_version() -> u32 {
    PQFORGE_ABI_VERSION
}

/// Creates an accelerator and writes its handle to `out`.
///
/// # Safety
///
/// `out` must be non-null, aligned, and valid for writing one
/// `pqforge_accelerator_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_accelerator_create(out: *mut PqforgeAccelerator) -> PqforgeError {
    if out.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    }
    // SAFETY: `out` was checked non-null and is valid for one write per the C
    // contract.
    unsafe { write_result(handle::create(), out) }
}

/// Destroys an accelerator handle.
///
/// Returns an invalid-argument error for a stale, forged, or already destroyed
/// handle.
#[unsafe(no_mangle)]
pub extern "C" fn pqforge_accelerator_destroy(handle: PqforgeAccelerator) -> PqforgeError {
    to_c(handle::destroy(handle))
}

/// Reads the accelerator capabilities.
///
/// # Safety
///
/// `out` must be non-null, aligned, and valid for writing one
/// `pqforge_capabilities_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_accelerator_capabilities(
    handle: PqforgeAccelerator,
    out: *mut PqforgeCapabilities,
) -> PqforgeError {
    if out.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    }
    let result = with_entry(handle, |entry| {
        Ok(PqforgeCapabilities::from_capabilities(
            &entry.accelerator.capabilities(),
        ))
    });
    // SAFETY: `out` was checked non-null and is valid for one write per the C
    // contract.
    unsafe { write_result(result, out) }
}

/// Reads the accelerator status code.
///
/// # Safety
///
/// `out` must be non-null, aligned, and valid for writing one `uint8_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_accelerator_status(
    handle: PqforgeAccelerator,
    out: *mut u8,
) -> PqforgeError {
    if out.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    }
    // SAFETY: `out` was checked non-null and is valid for one write per the C
    // contract.
    unsafe { write_result(with_entry(handle, |entry| Ok(entry.status_code())), out) }
}

/// Submits a descriptor and writes its completion.
///
/// # Safety
///
/// `descriptor` must be non-null, aligned, and valid for reading one
/// `pqforge_descriptor_t`; `completion` must be non-null, aligned, and valid
/// for writing one `pqforge_completion_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_accelerator_submit(
    handle: PqforgeAccelerator,
    descriptor: *const PqforgeDescriptor,
    completion: *mut PqforgeCompletion,
) -> PqforgeError {
    if descriptor.is_null() || completion.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    }
    // SAFETY: `descriptor` is non-null and valid for one read per the C
    // contract.
    let raw = unsafe { descriptor.read() };
    let result = raw
        .to_descriptor()
        .and_then(|descriptor| with_entry(handle, |entry| entry.submit(descriptor)))
        .map(|completion| PqforgeCompletion::from_completion(&completion));
    // SAFETY: `completion` is non-null and valid for one write per the C
    // contract.
    unsafe { write_result(result, completion) }
}

/// Queues a descriptor without waiting for completion.
///
/// # Safety
///
/// `descriptor` must be non-null, aligned, and valid for reading one
/// `pqforge_descriptor_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_accelerator_ring_push(
    handle: PqforgeAccelerator,
    descriptor: *const PqforgeDescriptor,
) -> PqforgeError {
    if descriptor.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    }
    // SAFETY: `descriptor` is non-null and valid for one read per the C
    // contract.
    let raw = unsafe { descriptor.read() };
    to_c(
        raw.to_descriptor()
            .and_then(|descriptor| with_entry(handle, |entry| entry.ring_push(descriptor))),
    )
}

/// Completes the oldest queued descriptor.
///
/// # Safety
///
/// `completion` must be non-null, aligned, and valid for writing one
/// `pqforge_completion_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_accelerator_ring_pop(
    handle: PqforgeAccelerator,
    completion: *mut PqforgeCompletion,
) -> PqforgeError {
    if completion.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    }
    let result = with_entry(handle, |entry| entry.ring_pop())
        .map(|completion| PqforgeCompletion::from_completion(&completion));
    // SAFETY: `completion` is non-null and valid for one write per the C
    // contract.
    unsafe { write_result(result, completion) }
}

/// Reads the number of queued descriptors.
///
/// # Safety
///
/// `out` must be non-null, aligned, and valid for writing one `uint32_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_accelerator_ring_len(
    handle: PqforgeAccelerator,
    out: *mut u32,
) -> PqforgeError {
    if out.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    }
    // SAFETY: `out` was checked non-null and is valid for one write per the C
    // contract.
    unsafe { write_result(with_entry(handle, |entry| entry.ring_len()), out) }
}

/// Zeroizes key material held by the accelerator.
#[unsafe(no_mangle)]
pub extern "C" fn pqforge_accelerator_zeroize(handle: PqforgeAccelerator) -> PqforgeError {
    to_c(with_entry(handle, |entry| entry.zeroize()))
}

/// Copies host bytes into the shared I/O window.
///
/// # Safety
///
/// `data` must be non-null when `len` is non-zero, aligned, and valid for
/// reading `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_accelerator_shared_io_write(
    handle: PqforgeAccelerator,
    offset: u32,
    data: *const u8,
    len: u32,
) -> PqforgeError {
    let length = match length_from_u32(len) {
        Ok(length) => length,
        Err(error) => return PqforgeError::from_error(error),
    };
    let input: &[u8] = if length == 0 {
        &[]
    } else if data.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    } else {
        // SAFETY: `data` is non-null and valid for `length` readable bytes per
        // the C contract.
        unsafe { core::slice::from_raw_parts(data, length) }
    };
    to_c(with_entry(handle, |entry| {
        entry.accelerator.write_shared_io(offset, input)
    }))
}

/// Copies shared I/O bytes back to the host.
///
/// # Safety
///
/// `out` must be non-null when `len` is non-zero, aligned, and valid for
/// writing `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_accelerator_shared_io_read(
    handle: PqforgeAccelerator,
    offset: u32,
    out: *mut u8,
    len: u32,
) -> PqforgeError {
    let length = match length_from_u32(len) {
        Ok(length) => length,
        Err(error) => return PqforgeError::from_error(error),
    };
    let output: &mut [u8] = if length == 0 {
        &mut []
    } else if out.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    } else {
        // SAFETY: `out` is non-null and valid for `length` writable bytes per
        // the C contract.
        unsafe { core::slice::from_raw_parts_mut(out, length) }
    };
    to_c(with_entry(handle, |entry| {
        entry.accelerator.read_shared_io(offset, output)
    }))
}

/// Reads one 32-bit word of the one-way OTP/eFuse array.
///
/// Only public OTP regions may be read. The OTP map reserves words for
/// root/helper material, device keys, and PUF secrets; those regions must
/// never be read through this ABI. `word_index` must be below
/// `PQFORGE_OTP_WORDS`.
///
/// # Safety
///
/// `out` must be non-null, aligned, and valid for writing one `uint32_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_otp_read(
    handle: PqforgeAccelerator,
    word_index: u32,
    out: *mut u32,
) -> PqforgeError {
    if out.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    }
    let result = with_entry(handle, |entry| entry.accelerator.otp_read(word_index));
    // SAFETY: `out` was checked non-null and is valid for one write per the C
    // contract.
    unsafe { write_result(result, out) }
}

/// Burns bits into one OTP word.
///
/// Irreversible: OTP bits only go 0 -> 1, and a request that would clear a
/// burned bit fails. The containing region must already be claimed and
/// enabled. This entry point is for provisioning paths only; it must never be
/// reachable from a host command protocol without quorum.
///
/// # Safety
///
/// `handle` must be a live accelerator handle from
/// `pqforge_accelerator_create`; the handle is validated, but a caller must
/// not rely on an arbitrary integer being accepted.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_otp_burn(
    handle: PqforgeAccelerator,
    word_index: u32,
    value: u32,
) -> PqforgeError {
    to_c(with_entry(handle, |entry| {
        entry.accelerator.otp_burn(word_index, value)
    }))
}

/// Reads one secure-element domain counter.
///
/// `domain` must be below `PQFORGE_SE_DOMAIN_COUNT`. A counter below its OTP
/// floor latches the SE and fails instead of returning the lower value.
///
/// # Safety
///
/// `out` must be non-null, aligned, and valid for writing one `uint32_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_se_counter_read(
    handle: PqforgeAccelerator,
    domain: u8,
    out: *mut u32,
) -> PqforgeError {
    if out.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    }
    let result = with_entry(handle, |entry| entry.accelerator.se_counter_read(domain));
    // SAFETY: `out` was checked non-null and is valid for one write per the C
    // contract.
    unsafe { write_result(result, out) }
}

/// Advances one secure-element domain counter to `target`.
///
/// `domain` must be below `PQFORGE_SE_DOMAIN_COUNT`. Counters never
/// decrement: a target below the current value latches the SE and fails. On
/// success `out` receives the new counter value.
///
/// # Safety
///
/// `out` must be non-null, aligned, and valid for writing one `uint32_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_se_counter_advance(
    handle: PqforgeAccelerator,
    domain: u8,
    target: u32,
    out: *mut u32,
) -> PqforgeError {
    if out.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    }
    let result = with_entry(handle, |entry| {
        entry.accelerator.se_counter_advance(domain, target)
    });
    // SAFETY: `out` was checked non-null and is valid for one write per the C
    // contract.
    unsafe { write_result(result, out) }
}

/// Raises one secure-element OTP floor.
///
/// `domain` must be below `PQFORGE_SE_DOMAIN_COUNT`. Floors are one-way: they
/// never decrease. A floor above the counter permanently rejects the older SE
/// image, so callers must be sure before raising it.
///
/// # Safety
///
/// `handle` must be a live accelerator handle from
/// `pqforge_accelerator_create`; the handle is validated, but a caller must
/// not rely on an arbitrary integer being accepted.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_se_set_otp_floor(
    handle: PqforgeAccelerator,
    domain: u8,
    floor: u32,
) -> PqforgeError {
    to_c(with_entry(handle, |entry| {
        entry.accelerator.se_set_otp_floor(domain, floor)
    }))
}

/// Reports secure-element status bits.
///
/// The bits are compared with `PQFORGE_SE_STATUS_PRESENT`,
/// `PQFORGE_SE_STATUS_READY`, and `PQFORGE_SE_STATUS_ROLLBACK_LATCHED`. An
/// absent secure element is an unsupported error, never a silent success.
///
/// # Safety
///
/// `out` must be non-null, aligned, and valid for writing one `uint8_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pqforge_se_status(
    handle: PqforgeAccelerator,
    out: *mut u8,
) -> PqforgeError {
    if out.is_null() {
        return PqforgeError::invalid_argument(DETAIL_NULL_POINTER);
    }
    let result = with_entry(handle, |entry| entry.accelerator.se_status());
    // SAFETY: `out` was checked non-null and is valid for one write per the C
    // contract.
    unsafe { write_result(result, out) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::PQFORGE_UNSUPPORTED;

    #[test]
    fn an_absent_secure_element_is_a_typed_error() -> pqforge_hal_regs::Result<()> {
        let handle = handle::create()?;
        handle::with_entry(handle, |entry| {
            entry.accelerator.set_secure_element_present(false);
            Ok(())
        })?;

        let mut status = 0_u8;
        // SAFETY: `status` is a live stack value valid for one write.
        let error = unsafe { pqforge_se_status(handle, &mut status) };
        assert_eq!(error.code, PQFORGE_UNSUPPORTED);

        let mut counter = 0_u32;
        // SAFETY: `counter` is a live stack value valid for one write.
        let error = unsafe { pqforge_se_counter_read(handle, 0, &mut counter) };
        assert_eq!(error.code, PQFORGE_UNSUPPORTED);

        // SAFETY: `counter` is a live stack value valid for one write.
        let error = unsafe { pqforge_se_counter_advance(handle, 0, 1, &mut counter) };
        assert_eq!(error.code, PQFORGE_UNSUPPORTED);

        // SAFETY: `handle` is live for the duration of this test.
        let error = unsafe { pqforge_se_set_otp_floor(handle, 0, 1) };
        assert_eq!(error.code, PQFORGE_UNSUPPORTED);

        handle::destroy(handle)?;
        Ok(())
    }
}
