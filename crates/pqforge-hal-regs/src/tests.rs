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
fn register_access_policies_match_their_documented_semantics() {
    use crate::regs::Access;

    assert_eq!(regs::CSR_STATUS_ACCESS, Access::ReadOnly);
    assert_eq!(regs::MAILBOX_STATUS_ACCESS, Access::ReadOnly);
    assert_eq!(regs::KEY_VAULT_DATA_ACCESS, Access::WriteOnly);
    assert_eq!(regs::RESERVED_MAGIC_ACCESS, Access::ReadOnly);
}

#[test]
fn secure_element_registers_are_ordered_before_the_otp() {
    use crate::regs::Access;

    let offsets = [
        regs::SE_STATUS,
        regs::SE_DOMAIN,
        regs::SE_COUNTER,
        regs::SE_COUNTER_TARGET,
        regs::SE_OTP_FLOOR,
        regs::SE_OTP_FLOOR_VALUE,
        regs::SE_ERROR,
    ];
    let mut previous = regs::RESERVED_MAGIC;
    for offset in offsets {
        assert_eq!(offset % 4, 0, "SE register {offset:#x} is not word aligned");
        assert!(offset > previous, "SE registers must be ascending");
        previous = offset;
    }

    assert_eq!(regs::SE_DOMAIN_COUNT, 5);
    assert_eq!(regs::SE_STATUS_PRESENT, 1);
    assert_eq!(regs::SE_STATUS_READY, 2);
    assert_eq!(regs::SE_STATUS_ROLLBACK_LATCHED, 4);

    assert_eq!(regs::SE_STATUS_ACCESS, Access::ReadOnly);
    assert_eq!(regs::SE_DOMAIN_ACCESS, Access::ReadWrite);
    assert_eq!(regs::SE_COUNTER_ACCESS, Access::ReadOnly);
    assert_eq!(regs::SE_COUNTER_TARGET_ACCESS, Access::WriteOnly);
    assert_eq!(regs::SE_OTP_FLOOR_ACCESS, Access::WriteOnly);
    assert_eq!(regs::SE_OTP_FLOOR_VALUE_ACCESS, Access::ReadOnly);
    assert_eq!(regs::SE_ERROR_ACCESS, Access::ReadOnly);

    assert_eq!(
        RESERVED.address(regs::SE_STATUS),
        Ok(ACCELERATOR_BASE + 0xF008)
    );
    assert_eq!(
        RESERVED.address(regs::SE_ERROR),
        Ok(ACCELERATOR_BASE + 0xF020)
    );
}

#[test]
fn reserved_block_fields_match_the_se_register_schema() {
    use crate::layout::ReservedBlock;

    assert_eq!(
        core::mem::offset_of!(ReservedBlock, se_status),
        regs::SE_STATUS as usize
    );
    assert_eq!(
        core::mem::offset_of!(ReservedBlock, se_domain),
        regs::SE_DOMAIN as usize
    );
    assert_eq!(
        core::mem::offset_of!(ReservedBlock, se_counter),
        regs::SE_COUNTER as usize
    );
    assert_eq!(
        core::mem::offset_of!(ReservedBlock, se_counter_target),
        regs::SE_COUNTER_TARGET as usize
    );
    assert_eq!(
        core::mem::offset_of!(ReservedBlock, se_otp_floor),
        regs::SE_OTP_FLOOR as usize
    );
    assert_eq!(
        core::mem::offset_of!(ReservedBlock, se_otp_floor_value),
        regs::SE_OTP_FLOOR_VALUE as usize
    );
    assert_eq!(
        core::mem::offset_of!(ReservedBlock, se_error),
        regs::SE_ERROR as usize
    );
    assert_eq!(
        core::mem::offset_of!(ReservedBlock, otp),
        regs::OTP_OFFSET as usize
    );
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
