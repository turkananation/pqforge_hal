# PQForge HAL

Zero-copy PQC accelerator runtime and hybrid failover SDK for the PQForge
post-quantum accelerator, written in Rust with a stable C ABI.

PQForge HAL is the software bottleneck between a host (ATE, Dart FFI, test
bench) and the accelerator RTL: descriptors, completions, faults, and key
zeroization must cross that boundary without allocation surprises, ambiguous
status codes, or unsafe sprawl. This repository is the foundry-grade scaffold
for that boundary.

**Assurance wording:** the engineering practices are *aligned with, not
certified to* NASA and JPL standards. No external certification has been
performed. See [`docs/assurance.md`](docs/assurance.md).

## Architecture

```text
+------------------------- Host / ATE / Dart FFI --------------------------+
|                                                                          |
|  C callers: pqforge_hal.h          Rust host: HostClient<Transport>       |
|            |                                  |                          |
|            v                                  v                          |
|  +------------------------- pqforge-hal-ffi (std) ------------------+   |
|  | generation-checked handles | repr(C) mirrors | one unsafe op/block |   |
|  +------------------------------+------------------------------------+   |
|                                 |                                       |
|  +------------------------------v------------------------------------+   |
|  | pqforge-hal-transport (std)  frames | CRC-32C | UART/SPI/PCIe     |   |
|  |                              simulated Caravel registers + engine |   |
|  +-------------------+------------------------------+----------------+   |
|                      |                              |                    |
|  +-------------------v----------------+  +----------v-----------------+  |
|  | pqforge-hal-core (no_std)          |  | pqforge-hal-mmio (no_std)  |  |
|  | descriptors | SPSC ring | faults   |  | volatile 32-bit r/w       |  |
|  | failover | policy | secrets         |  | unsafe: documented only  |  |
|  +-------------------+----------------+  +----------+-----------------+  |
|                      |                              |                    |
|  +-------------------v------------------------------v----------------+   |
|  | pqforge-hal-regs (no_std, forbid unsafe) memory map | bits | error |   |
|  +------------------------------+------------------------------------+   |
+---------------------------------|----------------------------------------+
                                  v
                    PQForge RTL / Caravel SoC / silicon
```

Trust boundaries: the C caller is untrusted, wire bytes are untrusted, the
MMIO pointer is a reviewed unsafe contract, and the hardware is not trusted to
behave. Every layer validates before it mutates or dereferences.

## Crates

| Crate | Responsibility | `no_std` | Unsafe |
| --- | --- | ---: | --- |
| `pqforge-hal-regs` | Memory map, register offsets, bit helpers, stable error codes | yes | forbidden |
| `pqforge-hal-mmio` | Volatile register reads/writes, key-vault zeroize strobe | yes | isolated, documented |
| `pqforge-hal-core` | Descriptors, completions, SPSC ring, faults, failover, secrets | yes | forbidden |
| `pqforge-hal-transport` | CRC-32C frames, host client, UART/SPI/PCIe bridges, simulation | no | forbidden |
| `pqforge-hal-ffi` | C ABI, `#[repr(C)]` types, generation-checked handles | no | isolated, documented |

## Memory map

Base `0x3000_0000`, 64 KiB: CSR `0x0000` (4 KiB, with the 64-slot
host-to-device descriptor ring at `0x0800`), mailbox `0x1000` (4 KiB, with
payload RAM at `0x0100` and the 64-slot device-to-host completion ring at
`0x0800`), instruction RAM `0x2000` (16 KiB), shared I/O `0x6000` (32 KiB),
key vault `0xE000` (4 KiB), reserved `0xF000` (4 KiB, with the secure-element
register block at `0x008` and the 2 KiB OTP/eFuse array at `0x0800`).
`register_schema.toml` is the single source for the map; the Rust contract and
`include/pqforge_hal_regs.hpp` are generated from it. See
[`docs/interface-control.md`](docs/interface-control.md).

## Guarantees

- No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`,
  implicit indexing, or lint suppression in `crates/**/*.rs`.
- Typed `Result<T, Error>` everywhere, with a single `#[repr(i32)]` status
  contract and an eight-byte `#[repr(C)]` error.
- Core crates are `no_std` and allocation-free; logic crates forbid `unsafe`.
- Unsafe exists only in the MMIO pointer boundary and the C ABI, one
  documented operation per block.
- `#[repr(C)]` ABI types have explicit reserved fields and compile-time layout
  assertions, mirrored by C `_Static_assert`s.
- Secrets use `zeroize`/`ZeroizeOnDrop`; comparisons use
  `subtle::ConstantTimeEq`.
- Faults latch; failover is deterministic; recovery requires health credits
  and a cleared latch; fatal faults request zeroization.

## Non-claims

- Not full PQC algorithm implementations. The transport engine is a
  deterministic **non-cryptographic** simulation.
- No silicon, FPGA, or Caravel bring-up validation in this scaffold.
- No DMA/cache coherency guarantee; no OS buffer-pinning guarantee.
- No PCIe/SPI/UART timing or signal-integrity claim.
- No FIPS 140-3, CMVP, ACVP, side-channel, or fault-injection certification.
- Not NASA/JPL certified or flight-qualified.

## Verification

| Gate | Evidence |
| --- | --- |
| Format / lint | `cargo fmt --check`, clippy `-D warnings` (60-line function threshold) |
| Tests | 74 tests across five crates (17 regs, 5 mmio, 15 core, 22 transport, 15 FFI) |
| Kani | 5/5 harnesses for ring and failover (`kani/`) |
| RISC-V `no_std` | regs, mmio, core build for `riscv32imac-unknown-none-elf` |
| Size budget | regs 338/2048 B, mmio 287/2048 B, core 502/4096 B `.text` |
| C header | cbindgen diff, C11 `_Static_assert`s, C++17 include |
| FFI smoke | C link/run against `libpqforge_hal_ffi.a` |
| Memory safety | no-alloc, unsafe-boundary, and hygiene scripts |
| Supply chain | exact-pinned deps, committed lockfile, cargo-deny |

The fuzz projects under `fuzz/` compile-check and are optional longer-running
campaigns; the blocking suite is deterministic.

## Build and test

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo test --workspace --doc --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked

scripts/check-no-std.sh
scripts/check-no-alloc.sh
scripts/check-unsafe.sh
scripts/check-hygiene.sh
scripts/check-size.sh
scripts/check-headers.sh      # requires cbindgen 0.29.4
scripts/check-ffi-smoke.sh
cargo check --manifest-path fuzz/Cargo.toml --locked

# Kani 0.68.0 installed via scripts/install-kani.sh:
cargo kani -p pqforge-hal-core
```

`scripts/check.sh` runs the local gates in sequence.

## Repository layout

```text
pqforge_hal/
├── Cargo.toml / Cargo.lock / rust-toolchain.toml
├── cbindgen.toml / clippy.toml / deny.toml / rustfmt.toml
├── include/pqforge_hal.h
├── crates/
│   ├── pqforge-hal-regs/
│   ├── pqforge-hal-mmio/
│   ├── pqforge-hal-core/
│   ├── pqforge-hal-transport/
│   └── pqforge-hal-ffi/
├── docs/                  architecture, requirements, assurance, safety case,
│                          hazard log, threat model, interface control, ADRs
├── kani/                  bounded harnesses for the ring and failover machine
├── fuzz/                  optional cargo-fuzz targets
├── tests/ffi_header_smoke.c
└── scripts/               local and CI verification gates
```

Every crate carries a `REVIEW.md` sized for one review sitting.

## Integration with the Yardenah stack

- **PQVerify** provides the golden-model/RTL differential harness this HAL is
  verified against.
- **PQFoundry** provisions device identity, keys, and audit state at the fab
  and ATE boundary.
- **Caravel SoC** hosts the accelerator register map; the simulated backend in
  this repository mirrors it.
- **Dart / ATE hosts** consume the C ABI through `pqforge_hal.h`.

## Security

Report suspected vulnerabilities privately as described in `SECURITY.md`.
Key material never belongs in shared I/O, logs, or error details.

## License

Apache-2.0. See `LICENSE`.
