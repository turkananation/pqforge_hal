# Review packet: `pqforge-hal-core`

Estimated human review time: **35–45 minutes**.

## 1. Purpose and non-goals

`pqforge-hal-core` is the transport-agnostic accelerator control layer:
validated descriptors and completions, the capability and accelerator
contract, a fixed-capacity SPSC descriptor ring, a sticky fault latch, the
hybrid failover state machine, and zeroizing secret storage.

Non-goals: register layout, pointer access, transport framing, the C ABI,
actual cryptographic operations, and silicon behavior.

## 2. Trust boundary and dataflow

```text
Untrusted descriptors, fault reports, health probes, keys
                            |
                            v
+--------------------------------------------------------------+
| pqforge-hal-core  (no_std, forbid unsafe, no alloc)           |
| descriptor -> ring -> accelerator trait -> completion         |
| fault -> failover policy -> state machine -> zeroize request  |
| secret -> Zeroize/ZeroizeOnDrop + ConstantTimeEq              |
+--------------------------------------------------------------+
             |                                  |
             v                                  v
    pqforge-hal-regs (status codes)     caller-provided backend
```

Every public fallible operation validates lengths, ranges, flags, reserved
words, sequence numbers, and state before mutating anything.

## 3. Public API

- `descriptor::{Descriptor, IoRange, Opcode, Completion, FLAG_LAST, FLAG_IRQ,
  DESCRIPTOR_WORDS, COMPLETION_WORDS, MAX_INPUT_BYTES, MAX_OUTPUT_BYTES,
  ADDRESS_ALIGNMENT}`.
- `accelerator::{PqcAccelerator, AcceleratorStatus, Capabilities, FAMILY_*}`.
- `ring::DescriptorRing<N>` with `push`, `pop`, `len`, `is_empty`, `is_full`,
  `capacity`.
- `fault::{FaultKind, FaultSeverity, FaultStatus}`.
- `policy::{FailoverPolicy, ZeroizePolicy}`.
- `failover::{FailoverMachine, FailoverState, FailoverAction, FailoverEvent}`.
- `secret::SecretBytes<N>`.
- `error::{Error, ErrorCode, Result}`.

## 4. State machine and invariants

`DescriptorRing`: producer-owned `tail`, consumer-owned `head`, acquire/release
publication, atomic slot words, sequence numbers starting at one and increasing
by exactly one on both sides. Capacity is `N - 1`.

`FailoverMachine`:

```text
Hardware --fault--> Software --fault budget exhausted--> Failed
   ^                    |                                   |
   +-- try_recover -----+                                   |
   +---------------- reset_after_maintenance ---------------+
```

- Recovery requires enough healthy probes **and** a cleared fault latch.
- `Failed` is absorbing until explicit maintenance reset.
- Fatal faults request zeroization according to `ZeroizePolicy`.
- Invalid transitions return `ErrorCode::InvalidState`.

`SecretBytes`: constant-time equality via `subtle`, zeroize on drop, redacted
`Debug`.

## 5. Unsafe justification

None. The crate is `#![no_std]`, `#![forbid(unsafe_code)]`, and allocation-free.

## 6. Requirements mapped to tests

| ID | Requirement | Evidence |
| --- | --- | --- |
| HAL-R1 | Descriptor/completion encoding round-trips and validates | `tests::{descriptors_roundtrip_through_words, descriptors_reject_invalid_fields, completions_roundtrip_and_validate}` |
| HAL-R2 | IoRange rejects misalignment and out-of-window bounds | `tests::io_ranges_validate_alignment_and_window_bounds` |
| HAL-R3 | Capabilities validate ABI, family mask, limits, depth | `tests::capabilities_validate_abi_families_limits_and_depth` |
| HAL-R4 | Ring is FIFO, bounded, wraps, rejects sequence gaps | `tests::{ring_is_fifo_and_bounded, ring_wraps_and_rejects_sequence_gaps}`, Kani `ring_never_exceeds_capacity_and_keeps_order`, `filled_ring_reports_full_and_pops_fifo` |
| HAL-R5 | Fault latch is sticky until maintenance | `tests::fault_latch_is_sticky_until_maintenance` |
| HAL-R6 | Failover transitions are deterministic and guarded | `tests::{failover_walks_hardware_software_failed_and_back, failover_rejects_invalid_policy, zeroize_policy_controls_fault_response}`, `tests/failover_policy.rs`, Kani `failed_state_is_absorbing`, `recovery_succeeds_only_with_credits_and_cleared_faults`, `fatal_faults_follow_the_zeroize_policy` |
| HAL-R7 | Secrets compare in constant time, redact, and zeroize | `tests::secrets_compare_in_constant_time_and_redact_debug` |
| HAL-R8 | Accelerator trait is object-safe | `tests::accelerator_trait_is_object_safe_and_enforces_validation` |
| HAL-R9 | no_std/no-alloc/no-unsafe and text budget | RISC-V build, `scripts/check-{no-alloc,unsafe,size}.sh` |

## 7. Residual risks and claim limits

- The ring is data-race-free SPSC by construction, but multi-producer or
  multi-consumer use is a contract violation, not a compile error.
- Kani proves bounded properties for `DescriptorRing<4>` and short traces; it
  is not a proof of unbounded liveness or full functional correctness.
- Failover is a policy model. It does not measure real hardware health, and it
  cannot prove that a zeroize strobe reached the key vault.
- `SecretBytes` zeroization is a software guarantee; copies made outside the
  type (for example by a device or the OS) are out of scope.
- RISC-V release `.text` budget is 4096 B; current measured size is 502 B.

## 8. Review checklist

- [ ] Confirm every mutating operation validates before mutation.
- [ ] Confirm ring publication uses the intended acquire/release pairs.
- [ ] Confirm recovery cannot bypass a latched fault.
- [ ] Confirm Kani harness assumptions match the public API preconditions.
