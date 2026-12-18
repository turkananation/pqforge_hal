//! Generation-checked handle table.
//!
//! C callers hold a 64-bit value: a 32-bit generation in the upper half and a
//! slot index in the lower half. A destroyed handle never becomes valid again
//! because the generation is bumped before a slot is reused.

use std::sync::{Mutex, MutexGuard, OnceLock};

use pqforge_hal_core::accelerator::PqcAccelerator;
use pqforge_hal_core::descriptor::{Completion, Descriptor};
use pqforge_hal_core::ring::DescriptorRing;
use pqforge_hal_regs::{Error, Result};
use pqforge_hal_transport::sim::SimAccelerator;

const MAX_HANDLES: usize = 16;
const RING_DEPTH: usize = 8;
const HANDLE_SLOT_MASK: u64 = 0xFFFF_FFFF;

const DETAIL_HANDLE_INVALID: u32 = 0x1101;
const DETAIL_HANDLE_TABLE_FULL: u32 = 0x1102;

static HANDLES: OnceLock<Mutex<HandleTable>> = OnceLock::new();

pub(crate) struct Entry {
    pub(crate) generation: u32,
    pub(crate) ring: DescriptorRing<RING_DEPTH>,
    pub(crate) accelerator: SimAccelerator,
}

impl Entry {
    fn new(generation: u32, accelerator: SimAccelerator) -> Self {
        Self {
            generation,
            ring: DescriptorRing::new(),
            accelerator,
        }
    }

    pub(crate) fn submit(&mut self, descriptor: Descriptor) -> Result<Completion> {
        self.ring.push(descriptor)?;
        self.ring_pop()
    }

    pub(crate) fn ring_push(&mut self, descriptor: Descriptor) -> Result<()> {
        self.ring.push(descriptor)
    }

    pub(crate) fn ring_pop(&mut self) -> Result<Completion> {
        let descriptor = self.ring.pop()?;
        self.accelerator.submit(&descriptor)
    }

    pub(crate) fn ring_len(&self) -> Result<u32> {
        u32::try_from(self.ring.len()).map_err(|_| Error::internal(DETAIL_HANDLE_INVALID))
    }

    pub(crate) fn status_code(&self) -> u8 {
        self.accelerator.status() as u8
    }

    pub(crate) fn zeroize(&mut self) -> Result<()> {
        self.accelerator.zeroize()
    }
}

pub(crate) struct HandleTable {
    slots: [Option<Entry>; MAX_HANDLES],
    next_generation: u32,
}

impl HandleTable {
    const fn new() -> Self {
        Self {
            slots: [const { None }; MAX_HANDLES],
            next_generation: 1,
        }
    }

    fn allocate(&mut self, accelerator: SimAccelerator) -> Result<u64> {
        for (index, slot) in self.slots.iter_mut().enumerate() {
            if slot.is_none() {
                let generation = self.next_generation;
                let next = generation.wrapping_add(1);
                self.next_generation = if next == 0 { 1 } else { next };
                *slot = Some(Entry::new(generation, accelerator));
                let index =
                    u64::try_from(index).map_err(|_| Error::internal(DETAIL_HANDLE_INVALID))?;
                return Ok((u64::from(generation) << 32) | index);
            }
        }
        Err(Error::out_of_range(DETAIL_HANDLE_TABLE_FULL))
    }

    fn entry(&mut self, handle: u64) -> Result<&mut Entry> {
        let (index, generation) = decode(handle)?;
        let slot = self
            .slots
            .get_mut(index)
            .ok_or(Error::invalid_argument(DETAIL_HANDLE_INVALID))?;
        match slot {
            Some(entry) if entry.generation == generation => Ok(entry),
            _ => Err(Error::invalid_argument(DETAIL_HANDLE_INVALID)),
        }
    }

    fn release(&mut self, handle: u64) -> Result<()> {
        let (index, generation) = decode(handle)?;
        let slot = self
            .slots
            .get_mut(index)
            .ok_or(Error::invalid_argument(DETAIL_HANDLE_INVALID))?;
        match slot {
            Some(entry) if entry.generation == generation => {
                *slot = None;
                Ok(())
            }
            _ => Err(Error::invalid_argument(DETAIL_HANDLE_INVALID)),
        }
    }
}

fn decode(handle: u64) -> Result<(usize, u32)> {
    if handle == 0 {
        return Err(Error::invalid_argument(DETAIL_HANDLE_INVALID));
    }
    let generation = (handle >> 32) as u32;
    if generation == 0 {
        return Err(Error::invalid_argument(DETAIL_HANDLE_INVALID));
    }
    let index = usize::try_from(handle & HANDLE_SLOT_MASK)
        .map_err(|_| Error::invalid_argument(DETAIL_HANDLE_INVALID))?;
    Ok((index, generation))
}

fn table() -> MutexGuard<'static, HandleTable> {
    let mutex = HANDLES.get_or_init(|| Mutex::new(HandleTable::new()));
    match mutex.lock() {
        Ok(guard) => guard,
        // No Rust panic may cross a critical section; a poisoned lock is a bug,
        // not a reason to lose the table.
        Err(poisoned) => poisoned.into_inner(),
    }
}

pub(crate) fn create() -> Result<u64> {
    let accelerator = SimAccelerator::new()?;
    table().allocate(accelerator)
}

pub(crate) fn destroy(handle: u64) -> Result<()> {
    table().release(handle)
}

pub(crate) fn with_entry<T>(
    handle: u64,
    operation: impl FnOnce(&mut Entry) -> Result<T>,
) -> Result<T> {
    let mut table = table();
    let entry = table.entry(handle)?;
    operation(entry)
}
