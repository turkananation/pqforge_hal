//! Simulated Caravel-style CSR register file.

use pqforge_hal_regs::layout::CSR_WINDOW_BYTES;
use pqforge_hal_regs::{Error, Result};

const DETAIL_OFFSET: u32 = 0x0E01;
const DETAIL_BOUNDS: u32 = 0x0E02;
const DETAIL_INDEX: u32 = 0x0E03;

/// Word-addressed backing store for the CSR window.
#[derive(Clone, Debug)]
pub struct SimRegisters {
    words: Vec<u32>,
}

impl SimRegisters {
    /// Number of 32-bit registers in the CSR window.
    pub const CSR_WORDS: usize = CSR_WINDOW_BYTES as usize / core::mem::size_of::<u32>();

    /// Creates a zeroed register file.
    pub fn new() -> Self {
        Self {
            words: vec![0; Self::CSR_WORDS],
        }
    }

    /// Reads one register by byte offset.
    ///
    /// # Errors
    ///
    /// Rejects misaligned and out-of-window offsets.
    pub fn read(&self, offset: u32) -> Result<u32> {
        let index = Self::index(offset)?;
        match self.words.get(index) {
            Some(value) => Ok(*value),
            None => Err(Error::internal(DETAIL_INDEX)),
        }
    }

    /// Writes one register by byte offset.
    ///
    /// # Errors
    ///
    /// Rejects misaligned and out-of-window offsets.
    pub fn write(&mut self, offset: u32, value: u32) -> Result<()> {
        let index = Self::index(offset)?;
        match self.words.get_mut(index) {
            Some(word) => {
                *word = value;
                Ok(())
            }
            None => Err(Error::internal(DETAIL_INDEX)),
        }
    }

    fn index(offset: u32) -> Result<usize> {
        if !offset.is_multiple_of(4) {
            return Err(Error::invalid_argument(DETAIL_OFFSET));
        }
        let end = offset
            .checked_add(4)
            .ok_or(Error::overflow(DETAIL_OFFSET))?;
        if end > CSR_WINDOW_BYTES {
            return Err(Error::out_of_range(DETAIL_BOUNDS));
        }
        match usize::try_from(offset / 4) {
            Ok(index) => Ok(index),
            Err(_) => Err(Error::internal(DETAIL_INDEX)),
        }
    }
}

impl Default for SimRegisters {
    fn default() -> Self {
        Self::new()
    }
}
