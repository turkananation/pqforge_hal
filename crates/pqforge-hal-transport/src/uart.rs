//! UART link configuration and byte-stream bridge.

use crate::error::{Error, Result};
use crate::host::Transport;

const DETAIL_BAUD: u32 = 0x0A01;
const DETAIL_DATA_BITS: u32 = 0x0A02;
const DETAIL_STOP_BITS: u32 = 0x0A03;

/// UART parity selection.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Parity {
    /// No parity bit.
    None = 0,
    /// Even parity.
    Even = 1,
    /// Odd parity.
    Odd = 2,
}

/// A validated UART line configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UartConfig {
    baud: u32,
    data_bits: u8,
    stop_bits: u8,
    parity: Parity,
}

impl UartConfig {
    /// Creates a configuration for 9600 to 12 Mbaud, 5–8 data bits, and
    /// one or two stop bits.
    ///
    /// # Errors
    ///
    /// Rejects baud rates, data widths, and stop-bit counts outside those
    /// ranges.
    pub const fn new(baud: u32, data_bits: u8, stop_bits: u8, parity: Parity) -> Result<Self> {
        if baud < 9_600 || baud > 12_000_000 {
            return Err(Error::out_of_range(DETAIL_BAUD));
        }
        if data_bits < 5 || data_bits > 8 {
            return Err(Error::out_of_range(DETAIL_DATA_BITS));
        }
        if stop_bits != 1 && stop_bits != 2 {
            return Err(Error::invalid_argument(DETAIL_STOP_BITS));
        }
        Ok(Self {
            baud,
            data_bits,
            stop_bits,
            parity,
        })
    }

    /// Returns the configured baud rate.
    pub const fn baud(&self) -> u32 {
        self.baud
    }

    /// Returns the configured data width.
    pub const fn data_bits(&self) -> u8 {
        self.data_bits
    }

    /// Returns the configured stop-bit count.
    pub const fn stop_bits(&self) -> u8 {
        self.stop_bits
    }

    /// Returns the configured parity.
    pub const fn parity(&self) -> Parity {
        self.parity
    }
}

/// Byte-stream bridge carrying frames over a UART-configured link.
#[derive(Debug)]
pub struct UartBridge<T: Transport> {
    inner: T,
    config: UartConfig,
}

impl<T: Transport> UartBridge<T> {
    /// Wraps a transport with a validated UART configuration.
    pub const fn new(inner: T, config: UartConfig) -> Self {
        Self { inner, config }
    }

    /// Returns the line configuration.
    pub const fn config(&self) -> UartConfig {
        self.config
    }

    /// Consumes the bridge and returns the transport.
    pub fn into_inner(self) -> T {
        self.inner
    }
}

impl<T: Transport> Transport for UartBridge<T> {
    fn send(&mut self, bytes: &[u8]) -> Result<()> {
        self.inner.send(bytes)
    }

    fn receive(&mut self) -> Result<Vec<u8>> {
        self.inner.receive()
    }
}
