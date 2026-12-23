# Review packet: `pqforge-hal-regs`

Estimated human review time: **20–30 minutes**.

## 1. Purpose and non-goals

`pqforge-hal-regs` is the safe, pure register-layout contract for the PQForge
accelerator: the 64 KiB memory map, CSR/mailbox/instruction/shared-I/O/key-vault
offsets, bit positions, and the stable status-code type shared by the HAL.

Non-goals: performing memory-mapped I/O (that is `pqforge-hal-mmio`), owning
accelerator state (`pqforge-hal-core`), transport framing
(`pqforge-hal-transport`), or the C ABI (`pqforge-hal-ffi`).

## 2. Trust boundary and dataflow

```text
Untrusted caller offsets, bit positions, window descriptors
                            |
                            v
+--------------------------------------------------------------+
| pqforge-hal-regs  (no_std, #![forbid(unsafe_code)], no alloc) |
| error.rs | bits.rs | regs.rs | layout.rs | generated.rs        |
+--------------------------------------------------------------+
                            |
                            v
Result<T, Error>; checked offsets and addresses, no panics
```

Every offset is validated against its window before an address is computed.
`checked_add`/`checked_shl` are used throughout, so malformed inputs return a
typed error instead of wrapping or panicking.

## 3. Public API

- `error::{Error, ErrorCode, Result}` with `#[repr(i32)]` status codes and a
  `#[repr(C)]` eight-byte `Error`.
- `bits::{mask, is_set, set, field, insert}`.
- `regs`: CSR, mailbox, instruction RAM, shared I/O, key vault, and reserved
  window register offsets plus bit masks (including the `SE_*` secure-element
  block); host-to-device and device-to-host ring geometry, mailbox payload, and
  OTP/eFuse offsets.
- `layout::{Window, WINDOWS, CSR, MAILBOX, INSTRUCTION, SHARED_IO, KEY_VAULT,
  RESERVED, CsrBlock, MailboxBlock, Instruction, InstructionRam,
  SharedIoBlock, KeyVaultBlock, ReservedBlock}`.

`regs.rs` and the block types in `generated.rs` are generated from
`register_schema.toml`; `layout.rs` keeps the `Window` abstraction.

## 4. State machine and invariants

The crate is stateless. Invariants:

- Windows are 4 KiB aligned, sorted, non-overlapping, and fit in the 64 KiB
  accelerator window (verified by tests).
- Every `#[repr(C)]` block has the exact size of its window and every sampled
  register offset matches its field offset (compile-time assertions).
- Rings are sized from the real ABI entry sizes (32-byte descriptor, 16-byte
  completion); the OTP/eFuse array never lies inside the mailbox window.
- `register_schema.toml` is the single source; generated Rust and C++ files are
  checked for drift in CI.
- The SE register block lies inside the reserved window before the OTP array,
  and access metadata matches documented semantics (write-only key material,
  read-only magic and status registers).
- Bit operations reject positions and shifts of 32 or greater.
- Address computation uses checked arithmetic and never wraps.

## 5. Unsafe justification

None. The crate is `#![no_std]`, `#![forbid(unsafe_code)]`, and allocates
nothing.

## 6. Requirements mapped to tests

| ID | Requirement | Evidence |
| --- | --- | --- |
| REG-R1 | Windows are aligned, ordered, disjoint, and in range | `tests::windows_are_aligned_sorted_and_non_overlapping` |
| REG-R2 | Register offsets resolve to the documented addresses | `tests::csr_register_addresses_match_the_memory_map` |
| REG-R3 | Out-of-window and overflowing offsets are rejected | `tests::{window_offsets_are_in_range, window_end_reports_overflow_instead_of_wrapping, address_computation_reports_overflow_instead_of_wrapping}` |
| REG-R4 | Bit helpers reject shifts beyond the register width | `tests::{bit_masks_reject_positions_beyond_the_register, bit_helpers_set_clear_and_extract_fields}` |
| REG-R5 | Status codes are stable and the C error layout is fixed | `tests::{error_codes_have_stable_numeric_statuses, error_is_repr_c_and_eight_bytes}` |
| REG-R6 | Block layouts match the memory map | compile-time `size_of`/`offset_of` assertions in `layout.rs` |
| REG-R7 | Generated Rust and C++ register files match the schema | `scripts/check-register-schema.sh` |
| REG-R8 | Rings hold real ABI entries and OTP is outside the mailbox window | `tests::{rings_are_sized_for_real_abi_entries, otp_is_outside_the_mailbox_window}` |
| REG-R9 | Register access metadata matches documented semantics | `tests::register_access_policies_match_their_documented_semantics` |
| REG-R10 | The SE block fits before the OTP without moving offsets | `tests::{secure_element_registers_are_ordered_before_the_otp, reserved_block_fields_match_the_se_register_schema}` |

## 7. Residual risks and claim limits

- The layout is a software contract. It matches this repository's documented
  memory map, not a silicon-validated register map; FPGA/ASIC bring-up remains
  required.
- Address arithmetic is 32-bit; the accelerator window is far below `u32::MAX`,
  but callers constructing synthetic windows can exercise the overflow paths.
- No Kani harness is attached to this crate; the layout invariants are
  exhaustive over the six fixed windows in unit tests.

## 8. Review checklist

- [ ] Confirm the memory map matches `docs/interface-control.md`.
- [ ] Confirm every block field offset is tied to a register constant.
- [ ] Confirm `register_schema.toml` is the only place a number is edited and
      that `scripts/check-register-schema.sh` passes.
- [ ] Confirm no helper can shift by 32 or silently wrap an address.
