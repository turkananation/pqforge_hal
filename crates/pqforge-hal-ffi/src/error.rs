//! C error type and stable status constants.

use pqforge_hal_regs::{Error, ErrorCode};

/// Success status.
pub const PQFORGE_OK: i32 = 0;
/// A caller-supplied argument failed validation.
pub const PQFORGE_INVALID_ARGUMENT: i32 = -1;
/// The operation is not valid for the current state.
pub const PQFORGE_INVALID_STATE: i32 = -2;
/// A supplied buffer has an unexpected length.
pub const PQFORGE_LENGTH_MISMATCH: i32 = -4;
/// A register, index, or address is outside its permitted range.
pub const PQFORGE_OUT_OF_RANGE: i32 = -5;
/// A checked arithmetic operation would overflow.
pub const PQFORGE_OVERFLOW: i32 = -6;
/// The request is not supported by this hardware revision.
pub const PQFORGE_UNSUPPORTED: i32 = -16;
/// An internal invariant was violated.
pub const PQFORGE_INTERNAL: i32 = -18;

pub(crate) const DETAIL_NULL_POINTER: u32 = 0x1001;
pub(crate) const DETAIL_SLICE_LENGTH: u32 = 0x1002;

/// Error value returned by every C entry point.
///
/// `code` is zero on success; compare it with [`PqforgeError::is_ok`] or the
/// `PQFORGE_*` constants. `detail` is module-defined diagnostic context and is
/// not part of the stable status contract.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PqforgeError {
    /// Stable status code.
    pub code: i32,
    /// Module-defined detail value.
    pub detail: u32,
}

impl PqforgeError {
    /// Success value.
    pub(crate) const OK: Self = Self {
        code: PQFORGE_OK,
        detail: 0,
    };

    /// Converts an internal HAL error into its stable C representation.
    pub const fn from_error(error: Error) -> Self {
        Self {
            code: error.status(),
            detail: error.detail(),
        }
    }

    /// Returns `true` when the status is success.
    pub const fn is_ok(self) -> bool {
        self.code == PQFORGE_OK
    }

    pub(crate) const fn invalid_argument(detail: u32) -> Self {
        Self {
            code: PQFORGE_INVALID_ARGUMENT,
            detail,
        }
    }
}

const _: () = assert!(PQFORGE_OK == ErrorCode::Ok.status());
const _: () = assert!(PQFORGE_INVALID_ARGUMENT == ErrorCode::InvalidArgument.status());
const _: () = assert!(PQFORGE_INVALID_STATE == ErrorCode::InvalidState.status());
const _: () = assert!(PQFORGE_LENGTH_MISMATCH == ErrorCode::LengthMismatch.status());
const _: () = assert!(PQFORGE_OUT_OF_RANGE == ErrorCode::OutOfRange.status());
const _: () = assert!(PQFORGE_OVERFLOW == ErrorCode::Overflow.status());
const _: () = assert!(PQFORGE_UNSUPPORTED == ErrorCode::Unsupported.status());
const _: () = assert!(PQFORGE_INTERNAL == ErrorCode::Internal.status());
const _: () = assert!(core::mem::size_of::<PqforgeError>() == 8);
const _: () = assert!(core::mem::align_of::<PqforgeError>() == 4);
const _: () = assert!(core::mem::offset_of!(PqforgeError, code) == 0);
const _: () = assert!(core::mem::offset_of!(PqforgeError, detail) == 4);
