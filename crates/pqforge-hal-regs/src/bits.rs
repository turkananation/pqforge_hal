//! Bit-field helpers for 32-bit memory-mapped registers.
//!
//! Every helper validates the bit position or shift before performing a shift,
//! so malformed register definitions return a typed error instead of
//! panicking in debug builds.

use crate::error::{Error, Result};

/// Returns the single-bit mask for `bit`, or [`ErrorCode::OutOfRange`] when
/// `bit` is 32 or greater.
///
/// [`ErrorCode::OutOfRange`]: crate::error::ErrorCode::OutOfRange
pub const fn mask(bit: u32) -> Result<u32> {
    match 1_u32.checked_shl(bit) {
        Some(value) => Ok(value),
        None => Err(Error::out_of_range(bit)),
    }
}

/// Returns `true` when every bit in `mask` is set in `value`.
pub const fn is_set(value: u32, mask: u32) -> bool {
    value & mask == mask
}

/// Sets or clears every bit in `mask`.
pub const fn set(value: u32, mask: u32, enabled: bool) -> u32 {
    if enabled { value | mask } else { value & !mask }
}

/// Extracts the field selected by `mask` and `shift`.
pub const fn field(value: u32, mask: u32, shift: u32) -> Result<u32> {
    if shift >= u32::BITS {
        return Err(Error::out_of_range(shift));
    }
    Ok((value & mask) >> shift)
}

/// Replaces the field selected by `mask` and `shift` with `field_value`.
///
/// Fails when the shift is out of range or when `field_value` has bits outside
/// the field.
pub const fn insert(value: u32, mask: u32, shift: u32, field_value: u32) -> Result<u32> {
    if shift >= u32::BITS {
        return Err(Error::out_of_range(shift));
    }
    let shifted_mask = mask >> shift;
    if field_value & !shifted_mask != 0 {
        return Err(Error::invalid_argument(field_value));
    }
    Ok((value & !mask) | ((field_value << shift) & mask))
}
