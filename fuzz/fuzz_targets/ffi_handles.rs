#![no_main]

use libfuzzer_sys::fuzz_target;
use pqforge_hal_ffi::ffi::{
    pqforge_accelerator_create, pqforge_accelerator_destroy, pqforge_accelerator_ring_pop,
    pqforge_accelerator_submit,
};
use pqforge_hal_ffi::types::{PqforgeAccelerator, PqforgeCompletion, PqforgeDescriptor};

fn word(data: &[u8], offset: usize) -> u32 {
    match data.get(offset..offset.saturating_add(4)) {
        Some([a, b, c, d]) => u32::from_le_bytes([*a, *b, *c, *d]),
        _ => 0,
    }
}

fn handle(data: &[u8]) -> u64 {
    match data.get(..8) {
        Some([a, b, c, d, e, f, g, h]) => u64::from_le_bytes([*a, *b, *c, *d, *e, *f, *g, *h]),
        _ => 0,
    }
}

fuzz_target!(|data: &[u8]| {
    let arbitrary_handle = handle(data);
    let mut completion = PqforgeCompletion {
        sequence: 0,
        status: 0,
        output_len: 0,
        reserved: 0,
    };
    // SAFETY: `completion` is a live stack value valid for one write; an
    // arbitrary handle must be rejected without dereferencing anything.
    let _ = unsafe { pqforge_accelerator_ring_pop(arbitrary_handle, &mut completion) };

    let mut created: PqforgeAccelerator = 0;
    // SAFETY: `created` is a live stack value valid for one write.
    let create = unsafe { pqforge_accelerator_create(&mut created) };
    if create.is_ok() {
        let descriptor = PqforgeDescriptor {
            sequence: word(data, 8),
            opcode: (word(data, 12) & 0xFFFF) as u16,
            flags: (word(data, 12) >> 16) as u16,
            input_len: word(data, 16),
            output_len: word(data, 20),
            input_addr: word(data, 24),
            output_addr: word(data, 28),
            key_handle: word(data, 32),
            reserved: word(data, 36),
        };
        let mut completion = PqforgeCompletion {
            sequence: 0,
            status: 0,
            output_len: 0,
            reserved: 0,
        };
        // SAFETY: the handle was created above and both structs are live
        // stack values.
        let _ = unsafe { pqforge_accelerator_submit(created, &descriptor, &mut completion) };
        let _ = pqforge_accelerator_destroy(created);
    }
});
