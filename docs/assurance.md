# Assurance basis and claim boundary

**Claim: this software is aligned with the practices below, not certified to
them.** No NASA, JPL, or other external body has reviewed or certified these
repositories. There is no flight-safety certification, no FIPS 140-3/CMVP
validation, and no ACVP conformance claim.

## Standards cited

| Document | How it is cited | Verification |
| --- | --- | --- |
| NPR 7150.2D, *NASA Software Engineering Requirements* | Lifecycle, requirements, reviews, configuration management practices | Revision D confirmed via NODIS on 2026-12-18; effective 2022-03-08, expires 2027-03-08 |
| NASA-STD-8739.8, *Software Assurance and Software Safety Standard* | Assurance and safety-analysis practices | Cited by document number only; the current revision was **not verified** in this environment (standards.nasa.gov unavailable) |
| NASA-STD-8719.13, *Software Safety Standard* | Hazard analysis and safety-case structure | Cited by document number only; the current revision was **not verified** in this environment |
| *The Power of Ten – Rules for Developing Safety Critical Code* (Holzmann, IEEE Computer, 2006) | Coding rules | Public paper; rules applied as described below |
| SpaceX-style practices | Hardware-in-the-loop, fault containment, deterministic recovery | No public SpaceX software certification standard exists; nothing is labelled "SpaceX certified" |

Anyone reusing this assurance argument must confirm the current revision of
each NASA standard at `standards.nasa.gov` before claiming alignment.

## JPL Power of Ten

| Rule | How this repository addresses it | Status |
| --- | --- | --- |
| 1. Simple control flow, no goto/setjmp, no recursion | Rust has no `goto`/`setjmp`; no recursive functions in HAL logic | Full (review) |
| 2. Fixed upper bounds on loops | Loops iterate slices, const-generic rings, or the 8-step CRC; Kani harnesses declare unwind bounds | Full |
| 3. No dynamic allocation after initialization | `no_std` core crates allocate nothing; host/FFI layers use `std` collections | Partial: core crates full, host layers use `std` |
| 4. Functions under 60 lines | `clippy::too_many_lines` with `too-many-lines-threshold = 60` | Full (CI gate) |
| 5. Assertion density ≥ 2 per function | Tests and Kani harnesses are assertion-heavy; production code uses typed validation rather than runtime asserts | Partial |
| 6. Smallest scope for data | Rust ownership, private fields, module-private internals | Full (review) |
| 7. Check return values and parameters | `unused_must_use = deny`, `Result` everywhere, validation before mutation | Full |
| 8. Preprocessor limited | No C preprocessor; Rust `macro_rules!` use is minimal and `cfg` is limited to `test`/`kani` | Partial / applicable as written |
| 9. Restricted pointers, one level of dereference | Unsafe confined to two crates; no pointer-to-pointer chains; one dereference per block | Full (review + script) |
| 10. All warnings, static analysis, zero warnings, test every change | `clippy -D warnings`, `rustdoc -D warnings`, Kani, cargo-deny, and CI on every push/PR | Full for per-change cadence; not a calendar-daily build |

Where the status is Partial, the limitation is stated rather than hidden.

## NPR 7150.2D practices mapped to artifacts

| Practice area | Artifact |
| --- | --- |
| Requirements | `docs/requirements.md` with stable IDs |
| Architecture and interface control | `docs/architecture.md`, `docs/interface-control.md` |
| Verification | `docs/verification-matrix.md`, CI workflow, Kani harnesses |
| Reviews | `crates/*/REVIEW.md`, `docs/review-checklist.md` |
| Configuration management | `Cargo.lock`, `rust-toolchain.toml`, exact-pinned dependencies |
| Safety | `docs/safety-case.md`, `docs/hazard-log.md` |
| Assurance | This document, `deny.toml`, supply-chain CI |

## Assurance and safety standards mapped

| Practice | Artifact | Limitation |
| --- | --- | --- |
| Software assurance planning | This document | Self-assessment only |
| Hazard identification and analysis | `docs/hazard-log.md` | Software hazards, no system-level FMEA |
| Safety requirements tracing | `docs/requirements.md`, `docs/verification-matrix.md` | No independent traceability review |
| Independent verification and validation | Not performed | Required before any flight claim |
| Threat analysis | `docs/threat-model.md` | No penetration test |
| Tool qualification | Not performed | Rust/clippy/Kani are not qualified tools |

## What is not claimed

- Not NASA or JPL certified, approved, or flight-qualified.
- Not FIPS 140-3 validated, not CMVP listed.
- Not ACVP conformant; the simulator is not a cryptographic implementation.
- No silicon, FPGA, or Caravel bring-up validation.
- No DMA or cache-coherency guarantee.
- No OS buffer-pinning guarantee.
- No PCIe/SPI/UART timing or signal-integrity claim.
- No side-channel, fault-injection, or physical-security evaluation.
- No independent review, formal RTL equivalence, or complete functional proof.

The honest summary: this is a disciplined foundation scaffold with a
defensible internal assurance argument, not a certified safety-critical
software package.
