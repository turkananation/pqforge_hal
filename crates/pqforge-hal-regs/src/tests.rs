//! Unit tests for the register-layout contract.

use crate::bits::{field, insert, is_set, mask, set};
use crate::error::{Error, ErrorCode};
use crate::layout::{
    ACCELERATOR_BASE, ACCELERATOR_WINDOW_BYTES, CSR, CSR_WINDOW_BYTES, INSTRUCTION, KEY_VAULT,
    MAILBOX, RESERVED, SHARED_IO, WINDOWS, Window,
};
use crate::regs;

#[test]
fn windows_are_aligned_sorted_and_non_overlapping() {
    let mut previous_end = 0_u32;
    for (index, window) in WINDOWS.iter().enumerate() {
        assert_eq!(
            window.offset() % 4096,
            0,
            "window {index} is not 4 KiB aligned"
        );
        assert_eq!(
            window.size() % 4096,
            0,
            "window {index} size is not 4 KiB aligned"
        );
        assert!(
            window.offset() >= previous_end,
            "window {index} overlaps its predecessor"
        );
        let end = window.end();
        assert!(end.is_ok(), "window {index} end overflows");
        if let Ok(end) = end {
            assert!(end <= ACCELERATOR_WINDOW_BYTES);
            previous_end = end;
        }
    }
}

#[test]
fn every_window_address_stays_inside_the_accelerator_window() {
    for window in WINDOWS {
        let address = window.address(0);
        assert!(address.is_ok());
        if let Ok(address) = address {
            assert!(address >= ACCELERATOR_BASE);
            assert!(address - ACCELERATOR_BASE < ACCELERATOR_WINDOW_BYTES);
        }
    }
}

#[test]
fn csr_register_addresses_match_the_memory_map() {
    assert_eq!(CSR.address(regs::CSR_CTRL), Ok(ACCELERATOR_BASE));
    assert_eq!(CSR.address(regs::CSR_STATUS), Ok(ACCELERATOR_BASE + 0x004));
    assert_eq!(CSR.address(regs::CSR_VERSION), Ok(ACCELERATOR_BASE + 0x0FC));
    assert_eq!(
        MAILBOX.address(regs::MAILBOX_COMMAND),
        Ok(ACCELERATOR_BASE + 0x1000)
    );
    assert_eq!(
        SHARED_IO.address(regs::SHARED_IO_CAPACITY),
        Ok(ACCELERATOR_BASE + 0x600C)
    );
    assert_eq!(
        KEY_VAULT.address(regs::KEY_VAULT_ZEROIZE),
        Ok(ACCELERATOR_BASE + 0xE010)
    );
    assert_eq!(
        RESERVED.address(regs::RESERVED_MAGIC),
        Ok(ACCELERATOR_BASE + 0xF004)
    );
}

#[test]
fn window_offsets_are_in_range() {
    assert_eq!(
        CSR.address(CSR_WINDOW_BYTES),
        Err(Error::out_of_range(4096))
    );
    assert!(INSTRUCTION.address(regs::INSTRUCTION_RAM_BYTES - 1).is_ok());
    assert!(INSTRUCTION.address(regs::INSTRUCTION_RAM_BYTES).is_err());
    assert!(MAILBOX.address(4096).is_err());
}

#[test]
fn window_end_reports_overflow_instead_of_wrapping() {
    let window = Window::new(u32::MAX - 3, 8);
    assert_eq!(window.end(), Err(Error::overflow(u32::MAX - 3)));
}

#[test]
fn address_computation_reports_overflow_instead_of_wrapping() {
    let window = Window::new(u32::MAX - 4, 8);
    assert!(matches!(
        window.address(4),
        Err(error) if error.code() == ErrorCode::Overflow
    ));
}

#[test]
fn bit_masks_reject_positions_beyond_the_register() {
    assert_eq!(mask(0), Ok(1));
    assert_eq!(mask(31), Ok(1 << 31));
    assert_eq!(mask(32), Err(Error::out_of_range(32)));
    assert_eq!(mask(u32::MAX), Err(Error::out_of_range(u32::MAX)));
}

#[test]
fn bit_helpers_set_clear_and_extract_fields() {
    let value = 0b1010_0000_u32;
    assert!(is_set(value, 1 << 7));
    assert!(!is_set(value, 1 << 6));
    assert_eq!(set(value, 1 << 6, true), 0b1110_0000);
    assert_eq!(set(value, 1 << 7, false), 0b0010_0000);

    let packed = insert(0, 0b1111 << 4, 4, 0b1010);
    assert_eq!(packed, Ok(0b1010_0000));
    if let Ok(packed) = packed {
        assert_eq!(field(packed, 0b1111 << 4, 4), Ok(0b1010));
    }
    assert_eq!(field(0, 0b1111, 32), Err(Error::out_of_range(32)));
    assert_eq!(
        insert(0, 0b1111 << 4, 4, 0b1_0000),
        Err(Error::invalid_argument(16))
    );
}

#[test]
fn error_codes_have_stable_numeric_statuses() {
    assert_eq!(ErrorCode::Ok.status(), 0);
    assert_eq!(ErrorCode::InvalidArgument.status(), -1);
    assert_eq!(ErrorCode::InvalidState.status(), -2);
    assert_eq!(ErrorCode::LengthMismatch.status(), -4);
    assert_eq!(ErrorCode::OutOfRange.status(), -5);
    assert_eq!(ErrorCode::Overflow.status(), -6);
    assert_eq!(ErrorCode::Unsupported.status(), -16);
    assert_eq!(ErrorCode::Internal.status(), -18);

    let error = Error::new(ErrorCode::InvalidArgument, 0x2A);
    assert_eq!(error.code(), ErrorCode::InvalidArgument);
    assert_eq!(error.detail(), 0x2A);
    assert_eq!(error.status(), -1);
    assert!(!error.is_ok());
    assert!(Error::new(ErrorCode::Ok, 0).is_ok());
}

#[test]
fn error_is_repr_c_and_eight_bytes() {
    assert_eq!(core::mem::size_of::<Error>(), 8);
    assert_eq!(core::mem::align_of::<Error>(), 4);
    assert_eq!(core::mem::offset_of!(Error, code), 0);
    assert_eq!(core::mem::offset_of!(Error, detail), 4);
}

#[test]
fn version_register_encodes_hardware_and_abi() {
    let version = (regs::HARDWARE_ID << 16) | regs::ABI_VERSION;
    assert_eq!(version >> 16, regs::HARDWARE_ID);
    assert_eq!(version & 0xFFFF, regs::ABI_VERSION);
}

#[test]
fn rings_are_sized_for_real_abi_entries() {
    assert_eq!(regs::H2D_RING_ENTRY_BYTES, 32);
    assert_eq!(regs::D2H_RING_ENTRY_BYTES, 16);
    assert_eq!(
        regs::H2D_RING_ENTRY_BYTES,
        core::mem::size_of::<crate::layout::DescriptorSlot>() as u32
    );
    assert_eq!(
        regs::D2H_RING_ENTRY_BYTES,
        core::mem::size_of::<crate::layout::CompletionSlot>() as u32
    );
    assert_eq!(
        regs::H2D_RING_BYTES,
        regs::H2D_RING_ENTRIES * regs::H2D_RING_ENTRY_BYTES
    );
    assert_eq!(
        regs::D2H_RING_BYTES,
        regs::D2H_RING_ENTRIES * regs::D2H_RING_ENTRY_BYTES
    );
}

#[test]
fn otp_is_outside_the_mailbox_window() {
    let otp_start = regs::OTP_ABSOLUTE_OFFSET;
    let otp_end = otp_start + regs::OTP_BYTES;
    let mailbox_start = regs::MAILBOX_WINDOW_OFFSET;
    let mailbox_end = mailbox_start + regs::MAILBOX_WINDOW_BYTES;
    assert!(otp_end <= mailbox_start || otp_start >= mailbox_end);
    assert_eq!(otp_start, RESERVED.offset() + regs::OTP_OFFSET);
}

#[test]
fn block_fields_match_the_register_schema() {
    assert_eq!(
        core::mem::offset_of!(crate::layout::CsrBlock, version),
        regs::CSR_VERSION as usize
    );
    assert_eq!(
        core::mem::offset_of!(crate::layout::CsrBlock, h2d_ring),
        regs::H2D_RING_OFFSET as usize
    );
    assert_eq!(
        core::mem::offset_of!(crate::layout::MailboxBlock, response),
        regs::MAILBOX_RESPONSE as usize
    );
    assert_eq!(
        core::mem::offset_of!(crate::layout::MailboxBlock, d2h_ring),
        regs::D2H_RING_OFFSET as usize
    );
    assert_eq!(
        core::mem::offset_of!(crate::layout::SharedIoBlock, capacity),
        regs::SHARED_IO_CAPACITY as usize
    );
    assert_eq!(
        core::mem::offset_of!(crate::layout::KeyVaultBlock, zeroize),
        regs::KEY_VAULT_ZEROIZE as usize
    );
    assert_eq!(
        core::mem::offset_of!(crate::layout::ReservedBlock, otp),
        regs::OTP_OFFSET as usize
    );
    assert_eq!(
        core::mem::size_of::<crate::layout::InstructionRam>(),
        regs::INSTRUCTION_RAM_BYTES as usize
    );
}
