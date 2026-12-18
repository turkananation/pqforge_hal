# Hazard log

Software-level hazards identified for the HAL scaffold. Severity uses
NASA-style qualitative categories: **Catastrophic**, **Critical**,
**Marginal**, **Negligible**. No quantitative likelihood analysis has been
performed, and hardware behavior is simulated.

| ID | Hazard | Cause | Effect | Severity | Mitigation | Verification | Residual |
| --- | --- | --- | --- | --- | --- | --- | --- |
| HZ-001 | Forged or stale handle reaches another session | Handle guessing, use after destroy | Wrong-session control or key use | Catastrophic | Generation + slot encoding, bounded table, zero never valid | `ffi_roundtrip::create_submit_destroy_roundtrip_rejects_stale_handles` | Generation wrap after 2^32 reuses |
| HZ-002 | Descriptor addresses outside shared I/O | Malformed descriptor | Out-of-bounds device access | Catastrophic | `IoRange` and `Descriptor::validate` bound offsets to 32 KiB | `io_ranges_validate_alignment_and_window_bounds`, `descriptors_reject_invalid_fields` | Caller must not reinterpret offsets as physical DMA |
| HZ-003 | Ring overwrites queued work | Producer passes consumer, multi-producer misuse | Lost or corrupted descriptors | Critical | SPSC index protocol, capacity `N-1`, full check, sequence checks | `ring_is_fifo_and_bounded`, Kani ring harnesses | Multi-producer misuse is a contract violation |
| HZ-004 | Fatal fault fails over without zeroizing keys | Policy ignored or wrong severity | Key material retained after fault | Catastrophic | `ZeroizePolicy`, fatal severity table, event flag | `failover_walks_hardware_software_failed_and_back`, Kani `fatal_faults_follow_the_zeroize_policy` | Hardware erase not confirmed |
| HZ-005 | Hardware reused while fault still latched | Recovery before maintenance | Repeated fault or corrupt results | Critical | `try_recover` rejects a latched fault and insufficient credits | `failover_walks_hardware_software_failed_and_back`, Kani `recovery_succeeds_only_with_credits_and_cleared_faults` | Policy cannot detect a hidden hardware fault |
| HZ-006 | Fault evidence cleared too early | Caller clears latch before reset | Lost diagnosis, unsafe retry | Marginal | Latch API named `clear_after_maintenance`, recovery requires cleared latch | `fault_latch_is_sticky_until_maintenance` | Clearing remains a caller responsibility |
| HZ-007 | Misaligned or out-of-range MMIO access | Bad offset or region | UB in unsafe code | Catastrophic | Checked alignment, bounds, and overflow before `.add`; one op per block | `rejects_misaligned_and_out_of_range_offsets`, `check-unsafe.sh` | Invalid mapped address remains a caller contract |
| HZ-008 | Corrupted frame accepted | Bit flips, truncation, attacker | Wrong command or response | Critical | Magic/version/kind/reserved/length checks, CRC-32C | `frame::tests::*` | CRC is not authentication |
| HZ-009 | Oversized length causes invalid slice | Length cast or unchecked end | UB in FFI slice creation | Catastrophic | `usize::try_from`, window bound, null check before `from_raw_parts` | `shared_io_roundtrips_through_the_c_abi`, `null_pointers_are_rejected_without_dereferencing` | Non-null invalid pointer remains UB |
| HZ-010 | Sequence wrap silently reuses numbers | `u32` overflow | Mismatched response accepted | Marginal | `checked_add` returns `Overflow` | `host.rs` sequence path, unit tests | Caller must recreate the client |
| HZ-011 | Poisoned handle mutex causes panic or lost table | Panic in critical section | Availability loss | Marginal | Poison recovered via `into_inner`, no unwrap | Clippy `unwrap_used`, code review | A bug that poisoned the lock remains |
| HZ-012 | C header drifts from Rust layout | Manual edits or stale generation | Memory corruption at ABI boundary | Critical | cbindgen diff gate, C `_Static_assert`s, Rust const asserts | `check-headers.sh`, `ffi_header_smoke.c` | Header and library must be shipped together |
| HZ-013 | Key zeroize silently fails | Hardware ignores strobe | Key retained | Catastrophic | Strobe request + policy + secret drop; readback is a hardware task | `hard_zeroize_strobe_targets_the_key_vault_register` | **Open**: software cannot confirm erase |
| HZ-014 | Simulated engine treated as cryptography | Misread scope | False security claim | Critical | Explicit non-crypto documentation in code and README | Review, `REVIEW.md` | Out-of-repo misuse cannot be prevented |

Open items HZ-013 (hardware confirmation) and all silicon-dependent behavior
require FPGA/ASIC bring-up and are not closed by this repository.
