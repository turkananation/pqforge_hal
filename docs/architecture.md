# Architecture

PQForge HAL is the Rust control surface for the PQForge post-quantum
accelerator. It separates the pure register contract, the volatile MMIO
boundary, the accelerator state machines, host transports, and the C ABI so
each layer can be reviewed on its own.

```text
                    +------------------------------------+
                    |        Host / ATE / Dart FFI       |
                    +----------------+-------------------+
                                     |
                          C ABI (pqforge_hal.h)
                                     |
+------------------------------------v------------------------------------+
| pqforge-hal-ffi        (std)  generation-checked handles, repr(C) types |
+------------------------------------+------------------------------------+
                                     |
+------------------------------------v------------------------------------+
| pqforge-hal-transport  (std)  frames, CRC-32C, UART/SPI/PCIe, simulation |
+----------------+-----------------------------------+--------------------+
                 |                                   |
+----------------v------------------+  +-------------v-------------------+
| pqforge-hal-core (no_std)         |  | pqforge-hal-mmio (no_std)       |
| descriptors, ring, fault, policy  |  | volatile register access        |
| failover, secrets                 |  | unsafe confined and documented  |
+----------------+------------------+  +-------------+-------------------+
                 |                                   |
+----------------v-----------------------------------v-------------------+
| pqforge-hal-regs (no_std, forbid unsafe)  memory map, bits, status     |
+-----------------------------------------------------------------------+
                                     |
                    +----------------v-------------------+
                    |   PQForge RTL / Caravel / silicon  |
                    +------------------------------------+
```

## Crate responsibilities

| Crate | Responsibility | `no_std` | Unsafe |
| --- | --- | ---: | --- |
| `pqforge-hal-regs` | Memory map, register offsets, bit helpers, stable status codes | yes | forbidden |
| `pqforge-hal-mmio` | Volatile 32-bit reads/writes, zeroize strobe | yes | isolated, documented |
| `pqforge-hal-core` | Descriptor/completion contract, SPSC ring, faults, failover, secrets | yes | forbidden |
| `pqforge-hal-transport` | CRC-32C frames, host client, UART/SPI/PCIe bridges, simulation | no | forbidden |
| `pqforge-hal-ffi` | C ABI, `#[repr(C)]` mirrors, handle table | no | isolated, documented |

## Accelerator memory map

Base address `0x3000_0000`, 64 KiB total.

| Window | Offset | Size | Purpose |
| --- | ---: | ---: | --- |
| CSR | `0x0000` | 4 KiB | Control, status, IRQ, command, error; host-to-device descriptor ring at `0x0800` (64 x 32 B) |
| Mailbox | `0x1000` | 4 KiB | Command/response FIFO; payload RAM at `0x0100` (1792 B); device-to-host completion ring at `0x0800` (64 x 16 B) |
| Instruction RAM | `0x2000` | 16 KiB | Accelerator microcode |
| Shared I/O | `0x6000` | 32 KiB | Host-visible input/output; no secrets |
| Key vault | `0xE000` | 4 KiB | Write-only key material; hardware zeroize |
| Reserved | `0xF000` | 4 KiB | Bring-up/test at `0x0000`; SE register block at `0x0008`; OTP/eFuse array at `0x0800` (2 KiB) |

`register_schema.toml` is the single source of truth for this map, the register
offsets, and the ring geometry. `scripts/generate-register-schema.sh` emits the
Rust contract (`crates/pqforge-hal-regs/src/generated.rs`) and the C++ header
(`include/pqforge_hal_regs.hpp`); both carry size and offset assertions, and
`scripts/check-register-schema.sh` fails on drift.

## Trust boundaries

1. **C caller → FFI**: handles, raw pointers, and lengths are untrusted.
   Null and length checks run before one documented dereference per block.
2. **Host → transport**: wire bytes are untrusted. The frame decoder validates
   magic, version, kind, reserved fields, length, and CRC before exposing a
   payload.
3. **Logic → MMIO**: only `pqforge-hal-mmio` dereferences device pointers, and
   only after bounds and alignment checks.
4. **Software → hardware**: the key vault is write-only; the zeroize strobe is
   a request that software cannot confirm.

## Failure behavior

- Every fallible API returns `Result<T, Error>` with a stable `#[repr(i32)]`
  status and a non-stable detail value.
- No panicking constructs are permitted in `crates/**/*.rs`.
- Faults latch; the failover machine moves hardware → software → failed and
  requires a cleared latch plus healthy probes before recovery.
- Fatal faults request key-vault zeroization according to policy.

## Claim boundary

This repository is a foundation scaffold. It contains a deterministic
simulated accelerator, not cryptographic implementations, and it has not been
validated against silicon, FPGA, or a certified ACVP corpus. See
`docs/assurance.md`.
