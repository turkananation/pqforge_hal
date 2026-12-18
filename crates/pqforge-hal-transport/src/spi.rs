//! SPI link configuration and full-duplex transfer bridge.

use crate::error::{Error, Result};
use crate::host::Transport;

const DETAIL_CLOCK: u32 = 0x0B01;
const DETAIL_WORD_BITS: u32 = 0x0B02;

/// SPI clock phase/polarity mode.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpiMode {
    /// Clock idle low, sample on leading edge.
    Mode0 = 0,
    /// Clock idle low, sample on trailing edge.
    Mode1 = 1,
    /// Clock idle high, sample on leading edge.
    Mode2 = 2,
    /// Clock idle high, sample on trailing edge.
    Mode3 = 3,
}

/// A validated SPI configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SpiConfig {
    clock_hz: u32,
    mode: SpiMode,
    word_bits: u8,
}

impl SpiConfig {
    /// Creates a configuration for 100 kHz to 50 MHz, eight-bit words.
    ///
    /// # Errors
    ///
    /// Rejects out-of-range clocks and word widths other than eight bits.
    pub const fn new(clock_hz: u32, mode: SpiMode, word_bits: u8) -> Result<Self> {
        if clock_hz < 100_000 || clock_hz > 50_000_000 {
            return Err(Error::out_of_range(DETAIL_CLOCK));
        }
        if word_bits != 8 {
            return Err(Error::invalid_argument(DETAIL_WORD_BITS));
        }
        Ok(Self {
            clock_hz,
            mode,
            word_bits,
        })
    }

    /// Returns the configured clock.
    pub const fn clock_hz(&self) -> u32 {
        self.clock_hz
    }

    /// Returns the configured mode.
    pub const fn mode(&self) -> SpiMode {
        self.mode
    }

    /// Returns the configured word width.
    pub const fn word_bits(&self) -> u8 {
        self.word_bits
    }
}

/// Full-duplex SPI bridge over a byte transport.
#[derive(Debug)]
pub struct SpiBridge<T: Transport> {
    inner: T,
    config: SpiConfig,
}

impl<T: Transport> SpiBridge<T> {
    /// Wraps a transport with a validated SPI configuration.
    pub const fn new(inner: T, config: SpiConfig) -> Self {
        Self { inner, config }
    }

    /// Returns the link configuration.
    pub const fn config(&self) -> SpiConfig {
        self.config
    }

    /// Performs one request/response transfer.
    ///
    /// # Errors
    ///
    /// Propagates transport errors from the send or receive phase.
    pub fn transfer(&mut self, request: &[u8]) -> Result<Vec<u8>> {
        self.inner.send(request)?;
        self.inner.receive()
    }

    /// Consumes the bridge and returns the transport.
    pub fn into_inner(self) -> T {
        self.inner
    }
}

impl<T: Transport> Transport for SpiBridge<T> {
    fn send(&mut self, bytes: &[u8]) -> Result<()> {
        self.inner.send(bytes)
    }

    fn receive(&mut self) -> Result<Vec<u8>> {
        self.inner.receive()
    }
}
