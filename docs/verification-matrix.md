# Verification matrix

Status is what this repository actually ran, not an aspiration. `pass` means
the gate passed locally on the pinned toolchain; CI runs the same commands.

| Requirement | Method | Evidence | Status |
| --- | --- | --- | --- |
| SYS-R1 | static scan | `scripts/check-hygiene.sh` | pass |
| SYS-R2 | static scan + clippy | `scripts/check-unsafe.sh`, `undocumented_unsafe_blocks` | pass |
| SYS-R3 | build + scan | `scripts/check-no-alloc.sh`, RISC-V builds | pass |
| SYS-R4 | review | `crates/*/REVIEW.md` | pass |
| SYS-R5 | compile-time layout + tests | `types.rs`/`error.rs` const assertions, `ffi_roundtrip` | pass |
| REG-R1 | unit test | `windows_are_aligned_sorted_and_non_overlapping` | pass |
| REG-R2 | unit test | `csr_register_addresses_match_the_memory_map` | pass |
| REG-R3 | unit test | `window_offsets_are_in_range`, `window_end_reports_overflow_instead_of_wrapping`, `address_computation_reports_overflow_instead_of_wrapping` | pass |
| REG-R4 | unit test | `bit_masks_reject_positions_beyond_the_register`, `bit_helpers_set_clear_and_extract_fields` | pass |
| REG-R5 | unit test | `error_codes_have_stable_numeric_statuses` | pass |
| REG-R6 | compile-time assertions | `layout.rs` `size_of`/`offset_of` assertions | pass |
| REG-R7 | generated-file diff | `scripts/check-register-schema.sh` | pass |
| REG-R8 | unit test | `rings_are_sized_for_real_abi_entries`, `otp_is_outside_the_mailbox_window` | pass |
| REG-R9 | unit test | `register_access_policies_match_their_documented_semantics` | pass |
| REG-R10 | unit test | `secure_element_registers_are_ordered_before_the_otp`, `reserved_block_fields_match_the_se_register_schema` | pass |
| MMIO-R1 | unit test | `writes_and_reads_roundtrip_at_register_offsets` | pass |
| MMIO-R2 | unit test | `rejects_misaligned_and_out_of_range_offsets` | pass |
| MMIO-R3 | unit test | `rejects_empty_and_misaligned_regions` | pass |
| MMIO-R4 | unit test | `hard_zeroize_strobe_targets_the_key_vault_register` | pass |
| MMIO-R5 | unit test | `zeroize_helpers_clear_buffers` | pass |
| MMIO-R6 | static scan | `scripts/check-unsafe.sh` | pass |
| HAL-R1 | unit test | `descriptors_roundtrip_through_words`, `descriptors_reject_invalid_fields`, `completions_roundtrip_and_validate` | pass |
| HAL-R2 | unit test | `io_ranges_validate_alignment_and_window_bounds` | pass |
| HAL-R3 | unit test | `capabilities_validate_abi_families_limits_and_depth` | pass |
| HAL-R4 | unit + Kani | `ring_is_fifo_and_bounded`, `ring_wraps_and_rejects_sequence_gaps`; Kani `ring_never_exceeds_capacity_and_keeps_order`, `filled_ring_reports_full_and_pops_fifo` | pass |
| HAL-R5 | unit test | `fault_latch_is_sticky_until_maintenance` | pass |
| HAL-R6 | unit + integration + Kani | `failover_walks_hardware_software_failed_and_back`, `zeroize_policy_controls_fault_response`, `tests/failover_policy.rs`; Kani `failed_state_is_absorbing`, `recovery_succeeds_only_with_credits_and_cleared_faults`, `fatal_faults_follow_the_zeroize_policy` | pass |
| HAL-R7 | unit test | `secrets_compare_in_constant_time_and_redact_debug` | pass |
| HAL-R8 | unit test | `accelerator_trait_is_object_safe_and_enforces_validation` | pass |
| HAL-R9 | size gate | `scripts/check-size.sh`: regs 338/2048 B, mmio 287/2048 B, core 502/4096 B | pass |
| TR-R1 | unit test | `crc32c_matches_the_standard_check_value` | pass |
| TR-R2 | unit test | `frame::tests::*` | pass |
| TR-R3 | unit test | `uart_config_validates_ranges`, `spi_config_validates_clock_and_word_width`, `pcie_config_requires_power_of_two_payloads` | pass |
| TR-R4 | unit test | `sim_registers_are_bounds_checked` | pass |
| TR-R5 | integration | `sim_transport::host_client_roundtrips_descriptors_through_the_simulated_accelerator` | pass |
| TR-R6 | integration | `sim_transport::host_client_reports_device_errors` | pass |
| TR-R7 | integration | `sim_transport::key_handle_requires_a_loaded_key` | pass |
| FFI-R1 | integration | `abi_version_matches_the_header_contract` | pass |
| FFI-R2 | integration | `create_submit_destroy_roundtrip_rejects_stale_handles` | pass |
| FFI-R3 | integration | `null_pointers_are_rejected_without_dereferencing` | pass |
| FFI-R4 | integration | `capabilities_and_status_reflect_the_simulated_backend` | pass |
| FFI-R5 | integration | `ring_push_pop_and_length_are_consistent` | pass |
| FFI-R6 | integration | `shared_io_roundtrips_through_the_c_abi` | pass |
| FFI-R7 | C + Rust static assertions | `tests/ffi_header_smoke.c`, `types.rs` const assertions | pass |
| FFI-R8 | header diff | `scripts/check-headers.sh` | pass |
| FFI-R9 | integration + unit | `otp_burn_is_one_way_and_readable_back`, `otp_burn_requires_a_claimed_and_enabled_region`, `otp_rejects_null_out_bad_handles_and_out_of_range_words`, `sim::otp::tests::*` | pass |
| FFI-R10 | integration + unit | `se_counters_read_and_advance_monotonically`, `se_domains_are_below_the_register_contract_limit`, `se_otp_floor_is_one_way_and_latches_a_rollback`, `se_floor_at_the_counter_is_accepted`, `se_rejects_null_outputs_and_stale_handles`, `an_absent_secure_element_is_a_typed_error`, `sim::se::tests::*` | pass |

## Gates

| Gate | Command | Status |
| --- | --- | --- |
| Format | `cargo fmt --all -- --check` | pass |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| Tests | `cargo test --workspace --all-targets --locked` | pass: 74 tests |
| Doc tests | `cargo test --workspace --doc --locked` | pass |
| Docs | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | pass |
| RISC-V `no_std` | `cargo build -p pqforge-hal-regs -p pqforge-hal-mmio -p pqforge-hal-core --target riscv32imac-unknown-none-elf --release --locked` | pass |
| Kani | `cargo kani -p pqforge-hal-core` | pass: 5 harnesses |
| Register schema | `scripts/check-register-schema.sh` | pass: generated files fresh, C++17 header smoke |
| C header | cbindgen diff, C11 smoke, C++17 include | pass |
| FFI smoke | C link/run over the static library | pass |
| Supply chain | `cargo-deny check` | pass |

Fuzz targets under `fuzz/` compile-check with `cargo check --manifest-path
fuzz/Cargo.toml --locked`; they are optional longer-running campaigns, not part
of the blocking deterministic suite.
