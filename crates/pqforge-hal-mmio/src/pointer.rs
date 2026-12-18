//! Raw memory-mapped region ownership.
//!
//! This module is the boundary where a caller asserts that an address range is
//! mapped device memory. All later reads and writes validate offsets against
//! the recorded length before touching the pointer.

use core::fmt;
use core::marker::PhantomData;
use core::ptr::NonNull;

use pqforge_hal_regs::{Error, Result};

const DETAIL_UNALIGNED_BASE: u32 = 0x0101;
const DETAIL_EMPTY_LENGTH: u32 = 0x0102;
const DETAIL_LENGTH_GRANULARITY: u32 = 0x0103;
const DETAIL_ADDRESS_OVERFLOW: u32 = 0x0104;
const DETAIL_MISALIGNED_OFFSET: u32 = 0x0105;
const DETAIL_OFFSET_OVERFLOW: u32 = 0x0106;
const DETAIL_OFFSET_OUT_OF_RANGE: u32 = 0x0107;
#[cfg(test)]
const DETAIL_TEST_SLICE: u32 = 0x0108;

/// An owned, bounds-checked view of a mapped device register region.
///
/// The region is `!Send` and `!Sync`: device registers are shared with
/// hardware, and moving the view across execution contexts must be an explicit
/// architectural decision rather than an accident.
pub struct MmioRegion {
    base: NonNull<u8>,
    len: usize,
    _not_send_sync: PhantomData<*mut ()>,
}

impl MmioRegion {
    /// Creates a region over `len` bytes starting at `base`.
    ///
    /// # Safety
    ///
    /// `base` must point to `len` bytes of memory that stay mapped for device
    /// access for the whole lifetime of the returned region. The memory must
    /// be 4-byte aligned, `len` must be a non-zero multiple of four, and no
    /// other Rust reference may alias the region while it is used. Volatile
    /// accesses through this region also require that the address range is
    /// valid for the target device, not ordinary RAM owned by another value.
    pub unsafe fn new(base: NonNull<u8>, len: usize) -> Result<Self> {
        let address = base.as_ptr() as usize;
        if !address.is_multiple_of(core::mem::align_of::<u32>()) {
            return Err(Error::invalid_argument(DETAIL_UNALIGNED_BASE));
        }
        if len == 0 {
            return Err(Error::invalid_argument(DETAIL_EMPTY_LENGTH));
        }
        if !len.is_multiple_of(core::mem::size_of::<u32>()) {
            return Err(Error::invalid_argument(DETAIL_LENGTH_GRANULARITY));
        }
        if address.checked_add(len).is_none() {
            return Err(Error::overflow(DETAIL_ADDRESS_OVERFLOW));
        }
        Ok(Self {
            base,
            len,
            _not_send_sync: PhantomData,
        })
    }

    /// Returns the region length in bytes.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when the region covers no bytes.
    ///
    /// Construction rejects empty regions, so this is always `false` for
    /// values created through [`MmioRegion::new`].
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub(crate) fn base(&self) -> NonNull<u8> {
        self.base
    }

    /// Validates a byte offset and converts it to a 32-bit register index.
    pub(crate) fn register_index(&self, offset: usize) -> Result<usize> {
        if !offset.is_multiple_of(core::mem::size_of::<u32>()) {
            return Err(Error::invalid_argument(DETAIL_MISALIGNED_OFFSET));
        }
        let end = match offset.checked_add(core::mem::size_of::<u32>()) {
            Some(end) => end,
            None => return Err(Error::overflow(DETAIL_OFFSET_OVERFLOW)),
        };
        if end > self.len {
            return Err(Error::out_of_range(DETAIL_OFFSET_OUT_OF_RANGE));
        }
        Ok(offset / core::mem::size_of::<u32>())
    }

    /// Builds a region over a test slice.
    ///
    /// # Safety contract
    ///
    /// Kept inside the boundary module: the slice is live and 4-byte aligned,
    /// and tests are single-threaded and keep the slice alive while the region
    /// exists.
    #[cfg(test)]
    pub(crate) fn from_test_slice(slice: &mut [u32]) -> Result<Self> {
        let base = NonNull::new(slice.as_mut_ptr().cast::<u8>())
            .ok_or(Error::invalid_argument(DETAIL_TEST_SLICE))?;
        let len = slice
            .len()
            .checked_mul(core::mem::size_of::<u32>())
            .ok_or(Error::overflow(DETAIL_TEST_SLICE))?;
        // SAFETY: the slice provides a live, aligned region of `len` bytes for
        // the duration of the test, and tests never share it across threads.
        unsafe { Self::new(base, len) }
    }

    /// Builds a region over a test byte buffer.
    ///
    /// # Safety contract
    ///
    /// As [`MmioRegion::from_test_slice`], but the caller controls alignment
    /// and length granularity to exercise rejection paths.
    #[cfg(test)]
    pub(crate) fn from_test_bytes(bytes: &mut [u8]) -> Result<Self> {
        let base =
            NonNull::new(bytes.as_mut_ptr()).ok_or(Error::invalid_argument(DETAIL_TEST_SLICE))?;
        // SAFETY: the buffer is live for the duration of the test and is never
        // shared across threads; invalid alignment or length is rejected.
        unsafe { Self::new(base, bytes.len()) }
    }
}

impl fmt::Debug for MmioRegion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MmioRegion")
            .field("base", &format_args!("{:#x}", self.base.as_ptr() as usize))
            .field("len", &self.len)
            .finish()
    }
}
