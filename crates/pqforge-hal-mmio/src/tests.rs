//! Unit tests for the MMIO boundary.

use crate::error::ErrorCode;
use crate::pointer::MmioRegion;
use crate::zeroize::{zeroize_array, zeroize_buffer};

#[test]
fn writes_and_reads_roundtrip_at_register_offsets() -> crate::Result<()> {
    let mut buffer = [0_u32; 4];
    {
        let region = MmioRegion::from_test_slice(&mut buffer)?;
        region.write32(0, 0xDEAD_BEEF)?;
        region.write32(12, 0x0102_0304)?;
        assert_eq!(region.read32(0), Ok(0xDEAD_BEEF));
        assert_eq!(region.read32(12), Ok(0x0102_0304));
    }
    assert_eq!(buffer.first(), Some(&0xDEAD_BEEF));
    assert_eq!(buffer.get(3), Some(&0x0102_0304));
    Ok(())
}

#[test]
fn rejects_misaligned_and_out_of_range_offsets() -> crate::Result<()> {
    let mut buffer = [0_u32; 2];
    let region = MmioRegion::from_test_slice(&mut buffer)?;
    assert_eq!(
        region.read32(2).map_err(|error| error.code()),
        Err(ErrorCode::InvalidArgument)
    );
    assert_eq!(
        region.read32(8).map_err(|error| error.code()),
        Err(ErrorCode::OutOfRange)
    );
    assert_eq!(
        region
            .write32(usize::MAX - 3, 1)
            .map_err(|error| error.code()),
        Err(ErrorCode::Overflow)
    );
    Ok(())
}

#[test]
fn rejects_empty_and_misaligned_regions() {
    let mut empty = [0_u32; 0];
    assert_eq!(
        MmioRegion::from_test_slice(&mut empty)
            .map(|_| ())
            .map_err(|error| error.code()),
        Err(ErrorCode::InvalidArgument)
    );

    let mut bytes = [0_u8; 8];
    let split = bytes.split_at_mut(1);
    assert_eq!(
        MmioRegion::from_test_bytes(split.1)
            .map(|_| ())
            .map_err(|error| error.code()),
        Err(ErrorCode::InvalidArgument)
    );

    let mut odd = [0_u8; 6];
    assert_eq!(
        MmioRegion::from_test_bytes(&mut odd)
            .map(|_| ())
            .map_err(|error| error.code()),
        Err(ErrorCode::InvalidArgument)
    );
}

#[test]
fn hard_zeroize_strobe_targets_the_key_vault_register() -> crate::Result<()> {
    let mut buffer = [0_u32; 8];
    {
        let region = MmioRegion::from_test_slice(&mut buffer)?;
        region.hard_zeroize_key_vault()?;
    }
    assert_eq!(buffer.get(4), Some(&1));
    Ok(())
}

#[test]
fn zeroize_helpers_clear_buffers() {
    let mut bytes = [0xAA_u8; 16];
    zeroize_buffer(&mut bytes);
    assert!(bytes.iter().all(|byte| *byte == 0));

    let mut array = [0x55_u8; 32];
    zeroize_array(&mut array);
    assert!(array.iter().all(|byte| *byte == 0));
}
