# Safety case

## Claim

**G1:** Within the claim boundary documented here, the PQForge HAL software
provides its documented memory-map, descriptor, ring, fault, failover,
transport, and C ABI behaviors using memory-safe Rust, with panic-capable
constructs excluded from `crates/`, and with unsafe code confined to two
documented boundaries.

G1 is an argument about software behavior in this repository. It is **not** a
claim that the system is safe for flight, that silicon behaves correctly, or
that the cryptographic algorithms are correct.

## Strategy

**S1 – Design argument:** the architecture separates pure layout, MMIO,
control logic, transport, and ABI; each crate has one responsibility and a
review packet (`docs/architecture.md`, `crates/*/REVIEW.md`).

**S2 – Verification argument:** each requirement in `docs/requirements.md` has
evidence in `docs/verification-matrix.md`: unit tests, integration tests,
Kani proofs for the ring and failover model, C header static assertions, C
link/run smoke, static boundary scans, and size budgets.

**S3 – Configuration argument:** the toolchain is pinned (`rust-toolchain.toml`),
dependencies are exact-pinned with a committed lockfile, the header is
diff-checked, and supply-chain policy is enforced with cargo-deny.

**S4 – Fault-containment argument:** faults latch; hardware failure moves to
software; exhausting the fault budget moves to `Failed`; recovery requires
healthy probes **and** a cleared latch; fatal faults request key-vault
zeroization (`docs/hazard-log.md`).

## Evidence

| Evidence | Location |
| --- | --- |
| Requirements and traceability | `docs/requirements.md`, `docs/verification-matrix.md` |
| Unit and integration tests | `crates/*/src/tests.rs`, `crates/*/tests/` |
| Bounded model checking | `kani/descriptor_ring.rs`, `kani/failover_policy.rs` |
| ABI layout | `types.rs`/`error.rs` const assertions, `tests/ffi_header_smoke.c` |
| Boundary enforcement | `scripts/check-unsafe.sh`, `scripts/check-hygiene.sh` |
| Resource budgets | `scripts/check-size.sh` |
| Supply chain | `deny.toml`, CI supply-chain job |
| Review packets | `crates/*/REVIEW.md` |

## Defeaters and limitations

- **D1:** The accelerator is simulated; no silicon or FPGA behavior is
  validated.
- **D2:** Kani proofs are bounded to short traces and `DescriptorRing<4>`.
- **D3:** No independent V&V or external assessment has been performed.
- **D4:** CRC-32C detects accidental corruption, not adversarial tampering.
- **D5:** The host/FFI layers use `std` allocation; the no-allocation argument
  covers the core crates only.
- **D6:** Side-channel and fault-injection resistance are out of scope.
- **D7:** The C ABI is version 1 and has no compatibility history yet.

## Conclusion

G1 is supported for the software as tested, subject to D1–D7. This is an
internal assurance argument. It is **aligned with, not certified to**, NASA and
JPL practices, and it is not a flight-safety case.
