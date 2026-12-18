//! Volatile 32-bit register reads.

use pqforge_hal_regs::Result;

use crate::pointer::MmioRegion;

impl MmioRegion {
    /// Reads one 32-bit register at `offset`.
    ///
    /// The offset must be four-byte aligned and lie inside the region.
    pub fn read32(&self, offset: usize) -> Result<u32> {
        let index = self.register_index(offset)?;
        // SAFETY: `register_index` proved that `index * 4 + 4` lies inside the
        // region, and the region constructor guarantees that the base pointer
        // covers that many mapped device bytes for this region's lifetime.
        let register = unsafe { self.base().as_ptr().cast::<u32>().add(index) };
        // SAFETY: `register` is valid, aligned, and inside the mapped region
        // produced above; a volatile read has no further Rust preconditions.
        let value = unsafe { register.read_volatile() };
        Ok(value)
    }
}
