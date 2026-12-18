# Contributing

## Before opening a pull request

1. Keep one responsibility per crate and one primary type per module.
2. No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`,
   implicit indexing, or lint suppression in `crates/**/*.rs`.
3. `unsafe` only in `pqforge-hal-mmio` or `pqforge-hal-ffi`, one operation per
   block, with a `SAFETY` justification.
4. Add or update tests and the crate `REVIEW.md` requirement mapping.
5. Update `docs/requirements.md`, `docs/verification-matrix.md`, and the
   interface-control document when behavior or the ABI changes.
6. Regenerate `include/pqforge_hal.h` with cbindgen 0.29.4 when the ABI
   changes, and bump `PQFORGE_ABI_VERSION` for incompatible changes.

## Local gates

Run `scripts/check.sh`, then `cargo kani -p pqforge-hal-core` and
`cargo-deny check` if the tools are installed. CI runs the same gates.

## Style

- Rust 2024 edition, pinned toolchain, 100-column formatting.
- Functions under 60 lines; no recursion.
- Errors are `Result<T, Error>` with stable numeric status codes.
- Commit messages: imperative subject, body explaining the why.
