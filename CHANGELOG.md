# Changelog

All notable changes to PQForge HAL are recorded here. The format follows
Keep a Changelog, and versions follow Semantic Versioning.

## [Unreleased]

### Added

- OTP C ABI: `pqforge_otp_read` and `pqforge_otp_burn`, with OTP bounds
  checks, strictly one-way burns (bits only go 0 -> 1), and a claimed plus
  enabled region requirement. Burning is irreversible and documented as
  provisioning-only.
- Secure-element C ABI: `pqforge_se_counter_read`,
  `pqforge_se_counter_advance`, `pqforge_se_set_otp_floor`, and
  `pqforge_se_status`, backed by five monotonic domains, one-way OTP floors,
  and a sticky fail-closed rollback latch. An absent SE is a typed error.
- Secure-element register block (`SE_STATUS`, `SE_DOMAIN`, `SE_COUNTER`,
  `SE_COUNTER_TARGET`, `SE_OTP_FLOOR`, `SE_OTP_FLOOR_VALUE`, `SE_ERROR`) in
  previously reserved words of the reserved window, beside the 2 KiB OTP
  array; no existing offset moved.
- `SE_DOMAIN_COUNT` register constant and C ABI constants for the OTP word
  count and SE status bits.

### Fixed

- Register-contract access policies now match documented semantics:
  `KEY_VAULT_DATA` is write-only, `RESERVED_MAGIC` is read-only, and
  `CSR_STATUS` / `MAILBOX_STATUS` are explicitly read-only.

## [0.2.0] - 2026-12-22

### Added

- Five-crate workspace: `pqforge-hal-regs`, `pqforge-hal-mmio`,
  `pqforge-hal-core`, `pqforge-hal-transport`, and `pqforge-hal-ffi`.
- 64 KiB accelerator memory map with compile-time layout assertions.
- Declarative `register_schema.toml` as the single source for the memory map,
  with generated Rust contract and C++ header (`pqforge_hal_regs.hpp`),
  layout asserts, 32-byte descriptor rings, and the OTP/eFuse array outside
  the mailbox window.
- Per-register access metadata in the schema (`rw`, `ro`, `wo`, `w1c`) and a
  `production` flag, generated into both the Rust contract and the C++ header.
- Security lifecycle registers in previously reserved words:
  `CSR.TAMPER_STATUS` (W1C), `CSR.ZEROIZE_TRIGGER` (write-only magic),
  `CSR.WATCHDOG_KICK` (write-only windowed sequence),
  `CSR.FAULT_INJECT_DIAG` (non-production only),
  `CSR.H2D_HEAD/TAIL_DOORBELL`, and `MAILBOX.D2H_HEAD/TAIL_DOORBELL`,
  with their policy constants.
- Volatile MMIO boundary with documented unsafe blocks.
- Validated descriptors/completions, SPSC descriptor ring, sticky faults, and
  deterministic hybrid failover with zeroize policy.
- CRC-32C framed UART/SPI/PCIe bridges and a simulated Caravel backend.
- C ABI with generation-checked handles, `#[repr(C)]` mirrors, and a
  cbindgen-generated header.
- Kani harnesses for ring capacity/order and failover invariants.
- Review packets, assurance documents, hazard log, threat model, and ADRs.

### Notes

- The lifecycle registers are an additive change inside ABI 1: no existing
  register offset, window size, ring geometry, or block size changed, and
  `CSR.VERSION` still reports hardware ID `0x5046` and ABI 1. A major bump was
  not required. Firmware that wants the new facilities rebuilds against this
  header; firmware built against the previous header keeps working.
- `pqforge_hal_regs.hpp` and the Rust contract are generated artifacts and are
  committed alongside the schema and generator, verified by
  `scripts/check-register-schema.sh`.

[Unreleased]: https://github.com/turkananation/pqforge_hal/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/turkananation/pqforge_hal/compare/v0.1.0...v0.2.0
