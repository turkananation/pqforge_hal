//! Unit tests for transport configuration and simulation helpers.

use crate::crc32c::{CRC32C_CHECK, Crc32c, crc32c};
use crate::pcie::{PcieConfig, PcieGeneration, PcieLanes};
use crate::sim::SimRegisters;
use crate::spi::{SpiConfig, SpiMode};
use crate::uart::{Parity, UartConfig};

#[test]
fn crc32c_matches_the_standard_check_value() {
    assert_eq!(crc32c(b"123456789"), CRC32C_CHECK);
    assert_eq!(crc32c(b""), 0);

    let mut incremental = Crc32c::new();
    incremental.update_slice(b"1234");
    incremental.update_slice(b"56789");
    assert_eq!(incremental.finalize(), CRC32C_CHECK);
}

#[test]
fn uart_config_validates_ranges() {
    assert!(UartConfig::new(115_200, 8, 1, Parity::None).is_ok());
    assert!(UartConfig::new(115_200, 8, 1, Parity::Even).is_ok());
    assert!(UartConfig::new(1, 8, 1, Parity::None).is_err());
    assert!(UartConfig::new(115_200, 9, 1, Parity::None).is_err());
    assert!(UartConfig::new(115_200, 8, 3, Parity::None).is_err());
}

#[test]
fn spi_config_validates_clock_and_word_width() {
    assert!(SpiConfig::new(1_000_000, SpiMode::Mode0, 8).is_ok());
    assert!(SpiConfig::new(1, SpiMode::Mode3, 8).is_err());
    assert!(SpiConfig::new(1_000_000, SpiMode::Mode1, 16).is_err());
}

#[test]
fn pcie_config_requires_power_of_two_payloads() {
    assert!(PcieConfig::new(PcieGeneration::Gen3, PcieLanes::X4, 512).is_ok());
    assert!(PcieConfig::new(PcieGeneration::Gen4, PcieLanes::X16, 4096).is_ok());
    assert!(PcieConfig::new(PcieGeneration::Gen1, PcieLanes::X1, 100).is_err());
    assert!(PcieConfig::new(PcieGeneration::Gen1, PcieLanes::X1, 1000).is_err());
    assert!(PcieConfig::new(PcieGeneration::Gen1, PcieLanes::X1, 8192).is_err());
}

#[test]
fn sim_registers_are_bounds_checked() -> crate::Result<()> {
    let mut registers = SimRegisters::new();
    assert_eq!(registers.read(0)?, 0);
    registers.write(0, 7)?;
    assert_eq!(registers.read(0)?, 7);
    assert!(registers.read(2).is_err());
    assert!(registers.read(4096).is_err());
    assert!(registers.write(4096, 1).is_err());
    Ok(())
}
