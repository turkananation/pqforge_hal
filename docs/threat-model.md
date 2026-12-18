# Threat model

## Assets

- Key material staged in the key vault or held by `SecretBytes`.
- Descriptor and completion integrity (work must not be silently altered).
- Handle integrity (a forged handle must not reach another session).
- Shared-I/O buffers (host-visible, explicitly **not** for secrets).
- Firmware/microcode integrity in instruction RAM.
- Audit evidence: fault latches and completion status.

## Adversaries and failure sources

| Source | Capability |
| --- | --- |
| Malicious C caller | Arbitrary handles, pointers, lengths, descriptors |
| Malformed wire data | Arbitrary frame bytes over UART/SPI/PCIe |
| Faulty hardware | Bus errors, timeouts, truncated transfers, stuck registers |
| Stale software state | Reused handles, latched faults, sequence wraparound |
| Supply chain | Malicious or vulnerable dependency |

Physical adversaries (probing, power analysis, fault injection) are **out of
scope** for this software-only packet.

## Trust boundaries and mitigations

| Boundary | Threats | Mitigations | Residual risk |
| --- | --- | --- | --- |
| C caller → FFI | Null/dangling pointers, forged handles, huge lengths | Null checks, `usize::try_from`, window bounds, generation-checked handles, `unsafe` contracts | Invalid non-null pointers remain UB |
| Wire → frame decoder | Truncation, trailing bytes, corrupted length/CRC | Exact length check, magic/version/kind/reserved validation, CRC-32C | CRC is not authentication |
| Frame → host client | Replayed or mismatched responses | Sequence echo check, kind check, exact payload word count | Sequence wrap returns a typed error |
| Host → accelerator | Out-of-window DMA-like offsets | Shared-I/O range validation in descriptor construction | Address is an offset, not a physical DMA address |
| Accelerator → key vault | Key leakage, failed zeroize | Write-only vault model, zeroize strobe, policy-driven zeroization, `SecretBytes` | Software cannot confirm hardware erase |
| Fault → failover | Premature recovery, lost fault evidence | Sticky latch, health credits, cleared-latch requirement, absorbing `Failed` | Policy cannot measure real hardware health |
| Supply chain | Vulnerable dependency | Exact pins, lockfile, cargo-deny advisories/licenses/sources | No provenance/SBOM signature yet |

## Entry points

- The C ABI in `crates/pqforge-hal-ffi/src/ffi.rs` (untrusted pointers and handles).
- `Frame::decode` in `crates/pqforge-hal-transport/src/frame.rs` (untrusted bytes).
- `Descriptor::from_words` / `IoRange::new` (untrusted descriptor words).
- `MmioRegion::new` (unsafe caller contract; trusted only after review).

## Out of scope

- Physical side channels, fault injection, and invasive attacks.
- Compromised host OS or allocator.
- DMA/cache coherency attacks on a real platform.
- Cryptographic correctness of ML-KEM/ML-DSA/SLH-DSA implementations (the
  simulated engine is explicitly non-cryptographic).
- Denial of service through the bounded handle table (returns an error).

## Residual risk summary

The largest software risks are an invalid non-null pointer from C, a CRC
collision accepted as integrity, a hardware zeroize that silently fails, and
the absence of hardware validation. The first is a documented ABI contract;
the others are listed in `docs/hazard-log.md` and the safety case.
