# ADR 0001: No allocation and no panics in core crates

## Status

Accepted.

## Context

PQForge HAL runs next to accelerator hardware where an allocation failure or
an unwinding panic can leave a queue or key vault in an unknown state. The
`no_std` core crates must be predictable on RISC-V targets with no allocator.

## Decision

- `pqforge-hal-regs`, `pqforge-hal-mmio`, and `pqforge-hal-core` are
  `#![no_std]` and do not use `alloc`.
- `crates/**/*.rs` contains no `unwrap`, `expect`, `panic!`, `todo!`,
  `unimplemented!`, `unreachable!`, or lint suppression. Enforced by
  `scripts/check-hygiene.sh` and workspace lints.
- Host crates (`pqforge-hal-transport`, `pqforge-hal-ffi`) may use `std`
  collections but keep the same panic prohibition.
- Compile-time assertions (`const _: () = assert!(...)`) are allowed because
  they cannot fail at runtime.

## Consequences

All failure paths are explicit `Result<T, Error>` values. Fixed-capacity data
structures replace `Vec` in core. Host layers pay for `std` allocation, which
the safety case records as a limitation.
