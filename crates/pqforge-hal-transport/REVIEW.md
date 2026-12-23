# Review packet: `pqforge-hal-transport`

Estimated human review time: **30–40 minutes**.

## 1. Purpose and non-goals

`pqforge-hal-transport` is the host-side link layer: CRC-32C framing, a
sequenced request/response client, UART/SPI/PCIe configuration and bridge
adapters, and a deterministic simulated Caravel register file and accelerator.

Non-goals: real hardware timing, DMA, cache coherency, PCIe/SPI signal
integrity, cryptographic correctness of the simulated engine, and the C ABI.

## 2. Trust boundary and dataflow

```text
Untrusted wire bytes, descriptors, host buffers
                    |
                    v
+--------------------------------------------------------------+
| pqforge-hal-transport  (std, forbid unsafe)                   |
| frame.rs: length/magic/version/kind/reserved/CRC validation    |
| host.rs: sequence allocation, request/response matching       |
| uart/spi/pcie.rs: validated link configuration and bridging    |
| sim/: register file and deterministic accelerator double      |
+--------------------------------------------------------------+
                    |
                    v
Frames and completions, or typed errors; no panics on bad input
```

## 3. Public API

- `crc32c::{crc32c, Crc32c, CRC32C_CHECK, CRC32C_POLYNOMIAL}`.
- `frame::{Frame, FrameKind, FRAME_MAGIC, FRAME_VERSION, HEADER_BYTES,
  MAX_PAYLOAD_BYTES, MAX_FRAME_BYTES}`.
- `host::{Transport, HostClient}`.
- `uart::{UartConfig, UartBridge, Parity}`.
- `spi::{SpiConfig, SpiBridge, SpiMode}`.
- `pcie::{PcieConfig, PcieBridge, PcieGeneration, PcieLanes}`.
- `sim::{SimRegisters, SimAccelerator, SimTransport, SimOtp, SimSecureElement}`.
- `error::{Error, ErrorCode, Result, from_io}`.

## 4. State machine and invariants

- `Frame::decode` rejects truncated or trailing bytes, wrong magic/version,
  unknown kinds, non-zero reserved fields, oversized payloads, and CRC
  mismatches before returning a payload slice.
- `HostClient` allocates sequence numbers with `checked_add`; a response must
  echo the request sequence and be a `Response` or `Error` frame.
- `SimRegisters` bounds-checks every offset against the CSR window.
- `SimAccelerator` enforces descriptor validation, key-handle presence, and a
  sticky fault. Its transform is explicitly non-cryptographic.
- `SimOtp` burns only set bits and requires the containing region to be
  claimed and enabled; `SimSecureElement` keeps per-domain counters and OTP
  floors one-way and latches on a rollback, failing closed afterwards.
- `SimTransport` turns a framed request into exactly one framed response.

## 5. Unsafe justification

None. The crate is `#![forbid(unsafe_code)]`; it is a `std` crate because it
owns `Vec`, `VecDeque`, and the host simulation.

## 6. Requirements mapped to tests

| ID | Requirement | Evidence |
| --- | --- | --- |
| TR-R1 | CRC-32C matches the standard check value and streams | `tests::crc32c_matches_the_standard_check_value` |
| TR-R2 | Frames round-trip and reject corruption | `frame::tests::*` |
| TR-R3 | UART/SPI/PCIe configuration is validated | `tests::{uart_config_validates_ranges, spi_config_validates_clock_and_word_width, pcie_config_requires_power_of_two_payloads}` |
| TR-R4 | Simulated registers are bounds-checked | `tests::sim_registers_are_bounds_checked` |
| TR-R5 | Host client round-trips descriptors through the simulated link | `tests/sim_transport.rs::host_client_roundtrips_descriptors_through_the_simulated_accelerator` |
| TR-R6 | Device errors surface as typed errors | `tests/sim_transport.rs::host_client_reports_device_errors` |
| TR-R7 | Key-handle policy is enforced | `tests/sim_transport.rs::key_handle_requires_a_loaded_key` |

## 7. Residual risks and claim limits

- The transport trait is a reliable byte-stream abstraction. A real UART can
  drop bytes; retry and resynchronization are not implemented.
- The PCIe bridge enforces the maximum payload size only; it makes no timing,
  ordering, or signal-integrity claim.
- The simulated engine is a deterministic stand-in, not ML-KEM/ML-DSA/SHA-3.
  Its outputs must not be used as cryptographic evidence.
- `from_io` keeps only an opaque platform error number; rich I/O context is
  lost by design at the HAL boundary.

## 8. Review checklist

- [ ] Confirm the decoder validates length before slicing.
- [ ] Confirm sequence numbers cannot be reused or wrapped silently.
- [ ] Confirm the simulation cannot be mistaken for a cryptographic model.
- [ ] Confirm bridge configuration ranges match the intended hardware.
