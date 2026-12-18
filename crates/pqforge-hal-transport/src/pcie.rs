//! PCIe bridge configuration with payload-size enforcement.

use crate::error::{Error, Result};
use crate::host::Transport;

const DETAIL_PAYLOAD: u32 = 0x0C01;
const DETAIL_MAX_PAYLOAD: u32 = 0x0C02;

/// PCIe link generation.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PcieGeneration {
    /// 2.5 GT/s.
    Gen1 = 1,
    /// 5 GT/s.
    Gen2 = 2,
    /// 8 GT/s.
    Gen3 = 3,
    /// 16 GT/s.
    Gen4 = 4,
}

/// PCIe lane width.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PcieLanes {
    /// One lane.
    X1 = 1,
    /// Two lanes.
    X2 = 2,
    /// Four lanes.
    X4 = 4,
    /// Eight lanes.
    X8 = 8,
    /// Sixteen lanes.
    X16 = 16,
}

/// A validated PCIe bridge configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PcieConfig {
    generation: PcieGeneration,
    lanes: PcieLanes,
    max_payload_bytes: u16,
}

impl PcieConfig {
    /// Creates a configuration with a 256–4096 byte, power-of-two maximum
    /// payload.
    ///
    /// # Errors
    ///
    /// Rejects payload sizes outside the supported range or not a power of
    /// two.
    pub const fn new(
        generation: PcieGeneration,
        lanes: PcieLanes,
        max_payload_bytes: u16,
    ) -> Result<Self> {
        if max_payload_bytes < 256
            || max_payload_bytes > 4096
            || max_payload_bytes.count_ones() != 1
        {
            return Err(Error::out_of_range(DETAIL_MAX_PAYLOAD));
        }
        Ok(Self {
            generation,
            lanes,
            max_payload_bytes,
        })
    }

    /// Returns the link generation.
    pub const fn generation(&self) -> PcieGeneration {
        self.generation
    }

    /// Returns the lane width.
    pub const fn lanes(&self) -> PcieLanes {
        self.lanes
    }

    /// Returns the maximum payload size.
    pub const fn max_payload_bytes(&self) -> u16 {
        self.max_payload_bytes
    }
}

/// PCIe bridge that enforces the negotiated maximum payload size.
#[derive(Debug)]
pub struct PcieBridge<T: Transport> {
    inner: T,
    config: PcieConfig,
}

impl<T: Transport> PcieBridge<T> {
    /// Wraps a transport with a validated PCIe configuration.
    pub const fn new(inner: T, config: PcieConfig) -> Self {
        Self { inner, config }
    }

    /// Returns the link configuration.
    pub const fn config(&self) -> PcieConfig {
        self.config
    }

    /// Consumes the bridge and returns the transport.
    pub fn into_inner(self) -> T {
        self.inner
    }
}

impl<T: Transport> Transport for PcieBridge<T> {
    fn send(&mut self, bytes: &[u8]) -> Result<()> {
        if bytes.len() > usize::from(self.config.max_payload_bytes()) {
            return Err(Error::length_mismatch(DETAIL_PAYLOAD));
        }
        self.inner.send(bytes)
    }

    fn receive(&mut self) -> Result<Vec<u8>> {
        self.inner.receive()
    }
}
