# ADR 0003: One stable error and status-code contract

## Status

Accepted.

## Context

Errors cross three boundaries: Rust logic, the RTL/hardware status field, and
the C ABI. Independent error enums would drift and break the numeric contract.

## Decision

- `pqforge-hal-regs::error::ErrorCode` is the single `#[repr(i32)]` status
  enum: `Ok = 0`, `InvalidArgument = -1`, `InvalidState = -2`,
  `LengthMismatch = -4`, `OutOfRange = -5`, `Overflow = -6`,
  `Unsupported = -16`, `Internal = -18`.
- `Error` is `#[repr(C)]` with the status and a `u32` detail value; it is
  exactly eight bytes.
- The C ABI mirrors it as `pqforge_error_t { int32_t code; uint32_t detail; }`
  plus `PQFORGE_*` constants. Compile-time assertions tie the C constants to
  the Rust discriminants.
- Existing values are never renumbered. New failures take new negative
  values. The `detail` field is explicitly not stable.
- Success is `code == 0`; callers must not infer success from a non-negative
  detail.

## Consequences

The hardware, Rust, and C layers share one numeric vocabulary. Error context
is limited to one `u32`, so rich messages are confined to `Display` on the
Rust side and to documentation.
