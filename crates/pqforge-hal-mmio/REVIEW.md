# Review packet: `pqforge-hal-mmio`

Estimated human review time: **25–35 minutes**.

## 1. Purpose and non-goals

`pqforge-hal-mmio` is the only place in the HAL where device pointers are
dereferenced. It owns a bounds-checked `MmioRegion`, volatile 32-bit reads and
writes, the key-vault hardware-zeroize strobe, and buffer zeroization helpers.

Non-goals: register layout (that is `pqforge-hal-regs`), accelerator state
machines (`pqforge-hal-core`), transport framing
(`pqforge-hal-transport`), and the C ABI (`pqforge-hal-ffi`).

## 2. Trust boundary and dataflow

```text
Caller-asserted mapped device address range
                    |
                    v
+--------------------------------------------------------------+
| pqforge-hal-mmio  (no_std, no alloc)                          |
| pointer.rs: MmioRegion::new (unsafe contract)                  |
| read.rs / write.rs: bounds check, then one volatile operation  |
| zeroize.rs: key-vault strobe + Zeroize for buffers             |
+--------------------------------------------------------------+
                    |
                    v
Device registers; Result<T, Error>, never a panic
```

`MmioRegion::new` is the single unsafe constructor. Every offset passes
`register_index` (alignment, `checked_add`, window bounds) before any pointer
arithmetic.

## 3. Public API

- `MmioRegion` with `new` (unsafe, documented), `len`, `is_empty`, `read32`,
  `write32`, `hard_zeroize_key_vault`.
- `zeroize::{zeroize_buffer, zeroize_array}`.
- `error::{Error, ErrorCode, Result}` re-exported from `pqforge-hal-regs`.

## 4. State machine and invariants

The region is stateless, but carries invariants:

- The base address is 4-byte aligned, the length is non-zero and a multiple of
  four, and `base + len` does not wrap.
- `register_index` rejects misaligned offsets and offsets whose four-byte
  access would leave the region.
- The region is `!Send` and `!Sync`; sharing it across execution contexts is an
  explicit architectural decision.
- Volatile access is not a synchronization primitive: it does not order
  against DMA or other cores.

## 5. Unsafe justification

`unsafe` appears only in `pointer.rs`, `read.rs`, `write.rs`, and
`zeroize.rs`, enforced by `scripts/check-unsafe.sh`.

- `pointer.rs`: `MmioRegion::new` stores a caller-provided pointer; the caller
  guarantees mapping, lifetime, alignment, and non-aliasing. Test-only
  constructors derive regions from live slices inside the boundary module.
- `read.rs` / `write.rs`: each function performs at most one pointer `.add`
  and one volatile read or write, each in its own block with a `SAFETY`
  comment. Bounds were proven immediately above.
- `zeroize.rs`: reuses the checked `write32` path for the hardware strobe.

Clippy enforces `undocumented_unsafe_blocks` and
`multiple_unsafe_ops_per_block`.

## 6. Requirements mapped to tests

| ID | Requirement | Evidence |
| --- | --- | --- |
| MMIO-R1 | Reads and writes round-trip at register offsets | `tests::writes_and_reads_roundtrip_at_register_offsets` |
| MMIO-R2 | Misaligned, out-of-range, and overflowing offsets are rejected | `tests::rejects_misaligned_and_out_of_range_offsets` |
| MMIO-R3 | Empty, misaligned, and non-word-sized regions are rejected | `tests::rejects_empty_and_misaligned_regions` |
| MMIO-R4 | The hardware-zeroize strobe targets the key vault register | `tests::hard_zeroize_strobe_targets_the_key_vault_register` |
| MMIO-R5 | Secret buffers are fully cleared | `tests::zeroize_helpers_clear_buffers` |
| MMIO-R6 | Unsafe is confined and documented | `scripts/check-unsafe.sh`, clippy unsafe lints |

## 7. Residual risks and claim limits

- The safety of `new` is entirely a caller contract. No software check can
  prove that an address is real device memory.
- Volatile operations are not atomic or ordered with respect to DMA; callers
  must add fences and cache maintenance where the platform requires them.
- `zeroize_buffer` clears ordinary memory; it cannot attest that hardware
  copies or caches were cleared. The key-vault strobe is a request, not a
  readback-verified erase.
- No Kani harness is attached; pointer dereferences are outside Kani's safety
  model in this scaffold.

## 8. Review checklist

- [ ] Confirm every unsafe block is one operation with a matching `SAFETY` comment.
- [ ] Confirm bounds are checked before `.add`.
- [ ] Confirm the mapping/lifetime contract is sufficient for the intended callers.
