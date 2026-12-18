# ADR 0002: Unsafe only at MMIO and FFI boundaries

## Status

Accepted.

## Context

Device pointers and C pointers are the two places where Rust's safety
guarantees end. Dispersing `unsafe` across logic crates would make review
intractable.

## Decision

- Only `pqforge-hal-mmio` and `pqforge-hal-ffi` may contain `unsafe`.
- Every other crate declares `#![forbid(unsafe_code)]`.
- Unsafe blocks are confined to allowlisted files:
  `pqforge-hal-mmio/src/{pointer,read,write,zeroize}.rs`,
  `pqforge-hal-ffi/src/ffi.rs`, and FFI tests.
- Each block performs one unsafe operation and carries a `SAFETY` comment
  naming the validated precondition.
- `clippy::undocumented_unsafe_blocks` and
  `clippy::multiple_unsafe_ops_per_block` are denied.
- `scripts/check-unsafe.sh` enforces the file allowlist in CI.

## Consequences

Reviewers can audit a small, enumerated surface. Pointer-taking FFI functions
are `unsafe extern "C"` with `# Safety` documentation. Adding a new unsafe
location requires updating this ADR, the script, and the crate review packet.
