# Changelog

All notable changes to PQForge HAL are recorded here. The format follows
Keep a Changelog, and versions follow Semantic Versioning.

## [Unreleased]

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
