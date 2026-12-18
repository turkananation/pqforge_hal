# Changelog

All notable changes to PQForge HAL are recorded here. The format follows
Keep a Changelog, and versions follow Semantic Versioning.

## [Unreleased]

### Added

- Five-crate workspace: `pqforge-hal-regs`, `pqforge-hal-mmio`,
  `pqforge-hal-core`, `pqforge-hal-transport`, and `pqforge-hal-ffi`.
- 64 KiB accelerator memory map with compile-time layout assertions.
- Volatile MMIO boundary with documented unsafe blocks.
- Validated descriptors/completions, SPSC descriptor ring, sticky faults, and
  deterministic hybrid failover with zeroize policy.
- CRC-32C framed UART/SPI/PCIe bridges and a simulated Caravel backend.
- C ABI with generation-checked handles, `#[repr(C)]` mirrors, and a
  cbindgen-generated header.
- Kani harnesses for ring capacity/order and failover invariants.
- Review packets, assurance documents, hazard log, threat model, and ADRs.

[Unreleased]: https://github.com/turkananation/pqforge_hal/compare/v0.1.0...HEAD
