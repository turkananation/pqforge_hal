# Review packet: `pqforge-hal-ffi`

Estimated human review time: **30–40 minutes**.

## 1. Purpose and non-goals

`pqforge-hal-ffi` is the C ABI for the PQForge accelerator HAL: stable status
codes, `#[repr(C)]` descriptor/completion/capability mirrors, generation-checked
opaque handles, and pointer-safe entry points.

Non-goals: cryptographic operations, device drivers, transport protocols, and
thread-safety guarantees beyond the handle table's own locking.

## 2. Trust boundary and dataflow

```text
Untrusted C caller: handles, pointers, lengths, descriptor bytes
                            |
                            v
+--------------------------------------------------------------+
| pqforge-hal-ffi (std)                                        |
| ffi.rs: null/length checks, one unsafe dereference per block  |
| handle.rs: Mutex-protected table, generation validation       |
| types.rs: repr(C) mirrors + compile-time layout assertions     |
+--------------------------------------------------------------+
                            |
                            v
pqforge-hal-core / pqforge-hal-transport; PqforgeError { code, detail }
```

## 3. Public API

- `error::{PqforgeError, PQFORGE_*}`.
- `types::{PqforgeAccelerator, PqforgeDescriptor, PqforgeCompletion,
  PqforgeCapabilities, PQFORGE_ABI_VERSION, PQFORGE_ACCELERATOR_*,
  PQFORGE_OTP_WORDS, PQFORGE_SE_DOMAIN_COUNT, PQFORGE_SE_STATUS_*}`.
- `ffi`: `pqforge_hal_abi_version`, `pqforge_accelerator_{create, destroy,
  capabilities, status, submit, ring_push, ring_pop, ring_len, zeroize,
  shared_io_write, shared_io_read}`, `pqforge_otp_{read, burn}`, and
  `pqforge_se_{counter_read, counter_advance, set_otp_floor, status}`.
- `handle::{HandleTable, Entry}` (implementation detail, `pub(crate)` members).

## 4. State machine and invariants

- A handle encodes a 32-bit generation and a slot index; zero is never valid.
- Destroy clears the slot; the generation advances before reuse, so stale
  handles fail with `PQFORGE_INVALID_ARGUMENT`.
- Every pointer is null-checked before any dereference, and every length is
  converted with `usize::try_from` and validated against the shared-I/O window.
- All shared state is behind one `Mutex`; poison is recovered, never unwrapped.
- Errors cross the ABI as `PqforgeError { code, detail }` with stable
  `code` values; `detail` is explicitly non-stable.
- OTP burns only set bits and require a claimed and enabled region; a refused
  burn leaves the word unchanged.
- SE counters and OTP floors only increase; a counter below its floor or a
  decreasing target latches the SE and every later operation fails closed.
  An absent SE is a typed error, never a silent success.

## 5. Unsafe justification

`unsafe` appears only in `ffi.rs` and the FFI tests, enforced by
`scripts/check-unsafe.sh`.

- Every pointer-taking entry point is `unsafe extern "C"` with a `# Safety`
  section describing alignment, validity, and length requirements.
- Each block performs one operation: one `ptr::read`, one `ptr::write`, or one
  `slice::from_raw_parts{,_mut}`. `SAFETY` comments reference the checks above.
- `not_unsafe_ptr_arg_deref` is avoided by marking pointer entry points unsafe;
  `undocumented_unsafe_blocks` and `multiple_unsafe_ops_per_block` are denied.

## 6. Requirements mapped to tests

| ID | Requirement | Evidence |
| --- | --- | --- |
| FFI-R1 | ABI version is stable | `tests/ffi_roundtrip.rs::abi_version_matches_the_header_contract` |
| FFI-R2 | Create/submit/destroy works and stale handles are rejected | `tests/ffi_roundtrip.rs::create_submit_destroy_roundtrip_rejects_stale_handles` |
| FFI-R3 | Null pointers are rejected without dereference | `tests/ffi_roundtrip.rs::null_pointers_are_rejected_without_dereferencing` |
| FFI-R4 | Capabilities and status mirror the backend | `tests/ffi_roundtrip.rs::capabilities_and_status_reflect_the_simulated_backend` |
| FFI-R5 | Ring operations are consistent through the ABI | `tests/ffi_roundtrip.rs::ring_push_pop_and_length_are_consistent` |
| FFI-R6 | Shared I/O copies both directions and rejects null | `tests/ffi_roundtrip.rs::shared_io_roundtrips_through_the_c_abi` |
| FFI-R7 | C layout matches Rust | `tests/ffi_header_smoke.c` `_Static_assert`s, `types.rs` const assertions |
| FFI-R8 | Header is reproducible | `scripts/check-headers.sh` cbindgen diff |
| FFI-R9 | OTP reads are bounds-checked and burns one-way and region-gated | `tests/otp_se.rs::{otp_burn_is_one_way_and_readable_back, otp_burn_requires_a_claimed_and_enabled_region, otp_rejects_null_out_bad_handles_and_out_of_range_words}` |
| FFI-R10 | SE domains, one-way counters/floors, latch, and absence are enforced | `tests/otp_se.rs::se_*`, `ffi::tests::an_absent_secure_element_is_a_typed_error` |

## 7. Residual risks and claim limits

- Passing an invalid non-null pointer is still undefined behavior; the ABI can
  document but not detect it.
- The handle table is bounded at 16 entries; exhaustion returns a typed error.
- Generation wrap after 2^32 reuses could in principle alias an old handle;
  the table size and generation scheme make this a documented limit.
- Thread safety is serialized by one mutex; sustained multi-core throughput is
  not claimed.
- The FFI exposes the simulated backend in this packet; it is not a
  cryptographic implementation.

## 8. Review checklist

- [ ] Confirm every raw pointer is checked before use.
- [ ] Confirm each unsafe block is one operation with a valid `SAFETY` argument.
- [ ] Confirm the header diff matches the Rust layout assertions.
