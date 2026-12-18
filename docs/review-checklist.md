# Review checklist

## Review packet (per crate)

- [ ] `REVIEW.md` states purpose and non-goals.
- [ ] Trust boundary and dataflow diagram is accurate.
- [ ] Every public API item is documented.
- [ ] State machine and invariants match the code.
- [ ] Unsafe justification lists every boundary and `SAFETY` argument.
- [ ] Requirement IDs map to real tests or gates.
- [ ] Residual risks and claim limits are honest.
- [ ] Estimated review time is plausible for the crate size.

## Code

- [ ] No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`,
      `unreachable!`, implicit indexing, or lint suppression.
- [ ] Every fallible path returns `Result<T, Error>`.
- [ ] Validation happens before mutation.
- [ ] Checked arithmetic on lengths, offsets, addresses, and counters.
- [ ] Loops are bounded; no recursion.
- [ ] Secrets use `Zeroize`/`ZeroizeOnDrop`; comparisons use `ConstantTimeEq`.
- [ ] `#[repr(C)]` types have explicit reserved fields and layout assertions.
- [ ] Every `unsafe` block is one operation with a valid `SAFETY` comment.
- [ ] No secret appears in `Debug`, errors, logs, or shared I/O.

## Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [ ] `cargo test --workspace --all-targets --locked`
- [ ] `cargo test --workspace --doc --locked`
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`
- [ ] RISC-V `no_std` builds for regs, mmio, core
- [ ] `scripts/check-no-alloc.sh`
- [ ] `scripts/check-unsafe.sh`
- [ ] `scripts/check-hygiene.sh`
- [ ] `scripts/check-size.sh`
- [ ] `scripts/check-headers.sh` (cbindgen diff, C11, C++17)
- [ ] `scripts/check-ffi-smoke.sh`
- [ ] `cargo kani -p pqforge-hal-core` (5 harnesses)
- [ ] `cargo-deny check`
- [ ] `cargo check --manifest-path fuzz/Cargo.toml --locked`

## Sign-off

| Role | Name | Date | Scope |
| --- | --- | --- | --- |
| Author | | | |
| Reviewer | | | |
| Security reviewer | | | |
| Safety reviewer | | | |

Sign-off records a review of the packet, not NASA/JPL certification.
