# Requirements

Requirement IDs are stable. Each is verified by the evidence named in
`docs/verification-matrix.md`. "Shall" statements describe software behavior
within this repository; none is a silicon, FIPS, or NASA certification claim.

## System

- **SYS-R1**: The Rust source under `crates/` shall contain no `unwrap`,
  `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, or lint
  suppression.
- **SYS-R2**: `unsafe` shall appear only in `pqforge-hal-mmio` and
  `pqforge-hal-ffi`, in allowlisted files, with one operation per block and a
  `SAFETY` justification.
- **SYS-R3**: `pqforge-hal-regs`, `pqforge-hal-mmio`, and `pqforge-hal-core`
  shall be `#![no_std]` and free of explicit allocator use.
- **SYS-R4**: Every crate shall have a `REVIEW.md` covering scope, trust
  boundary, API, invariants, unsafe justification, requirement mapping,
  residual risks, and review time.
- **SYS-R5**: Every fallible operation shall return `Result<T, Error>` with a
  `#[repr(C)]` eight-byte error carrying a stable `#[repr(i32)]` code.

## Register layout (`REG-*`)

- **REG-R1**: Windows shall be 4 KiB aligned, sorted, disjoint, and inside the
  64 KiB accelerator window.
- **REG-R2**: Register offsets shall resolve to the documented absolute
  addresses.
- **REG-R3**: Out-of-window and overflowing offsets shall return typed errors,
  never wrap.
- **REG-R4**: Bit helpers shall reject positions and shifts of 32 or greater.
- **REG-R5**: Status codes shall keep their numeric values across releases.
- **REG-R6**: `#[repr(C)]` blocks shall match their window sizes and sampled
  register offsets at compile time.
- **REG-R9**: Register access metadata shall match each register's documented
  semantics.
- **REG-R10**: An added register block shall fit inside its window without
  moving existing offsets or overlapping an existing region.

## MMIO (`MMIO-*`)

- **MMIO-R1**: A region shall support 32-bit volatile read/write round-trips.
- **MMIO-R2**: Misaligned, out-of-range, and overflowing offsets shall be
  rejected before pointer arithmetic.
- **MMIO-R3**: Empty, misaligned, and non-word-sized regions shall be rejected.
- **MMIO-R4**: The hardware-zeroize strobe shall target the key-vault register.
- **MMIO-R5**: Secret buffers shall be fully overwritten by zeroize helpers.
- **MMIO-R6**: Unsafe shall be confined to allowlisted boundary modules with
  documented blocks.

## Accelerator control (`HAL-*`)

- **HAL-R1**: Descriptor and completion words shall round-trip and reject
  invalid flags, lengths, addresses, reserved words, and statuses.
- **HAL-R2**: Shared-I/O ranges shall be aligned and inside the 32 KiB window.
- **HAL-R3**: Capabilities shall validate ABI version, family mask, limits, and
  ring depth.
- **HAL-R4**: The descriptor ring shall be FIFO, bounded to `N - 1`, wrap
  correctly, and reject sequence gaps.
- **HAL-R5**: Faults shall latch until an explicit maintenance clear.
- **HAL-R6**: Failover shall be deterministic, shall require health credits and
  a cleared latch for recovery, and shall make `Failed` absorbing until
  maintenance reset.
- **HAL-R7**: Secrets shall compare in constant time, redact `Debug`, and
  zeroize on drop.
- **HAL-R8**: `PqcAccelerator` shall be object-safe.
- **HAL-R9**: The core crates shall meet their RISC-V text budgets.

## Transport (`TR-*`)

- **TR-R1**: CRC-32C shall match the standard check value and support streaming.
- **TR-R2**: Frames shall round-trip and reject corruption, truncation,
  trailing bytes, bad magic/version/kind, and non-zero reserved fields.
- **TR-R3**: UART, SPI, and PCIe configurations shall be range-validated.
- **TR-R4**: Simulated registers shall bounds-check every offset.
- **TR-R5**: The host client shall round-trip descriptors over the simulated
  link.
- **TR-R6**: Device errors shall surface as typed errors.
- **TR-R7**: A non-zero key handle shall require a loaded key.

## C ABI (`FFI-*`)

- **FFI-R1**: The ABI version shall be stable and exported.
- **FFI-R2**: Create/submit/destroy shall work; destroyed handles shall be
  rejected after slot reuse.
- **FFI-R3**: Null pointers shall be rejected without dereference.
- **FFI-R4**: Capabilities and status shall mirror the backend.
- **FFI-R5**: Ring operations shall be consistent through the ABI.
- **FFI-R6**: Shared-I/O copies shall work both directions and reject null.
- **FFI-R7**: C layout shall match Rust via `_Static_assert` and compile-time
  Rust assertions.
- **FFI-R8**: The checked-in header shall be reproducible from cbindgen.
- **FFI-R9**: OTP reads shall be bounds-checked; burns shall be one-way and
  require a claimed and enabled region.
- **FFI-R10**: Secure-element domains shall be below five, counters and OTP
  floors one-way, and a rollback shall latch and fail closed; an absent SE
  shall be a typed error.
