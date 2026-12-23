//! Simulated one-way OTP/eFuse array.
//!
//! The array is the 2 KiB OTP region of the reserved window. Reads are raw
//! word reads; burns are bitwise OR writes that can never clear a bit.
//!
//! Claim/enable bookkeeping mirrors the firmware `pqfw::boot::OtpMap`
//! interface (words 256 and 257, one bit per region) so a burn cannot touch a
//! region that provisioning has not claimed and enabled. OTP ownership is
//! still split between the firmware map and this register contract; see
//! `docs/interface-control.md`.

use pqforge_hal_regs::regs::OTP_BYTES;
use pqforge_hal_regs::{Error, Result};

const DETAIL_BOUNDS: u32 = 0x0F01;
const DETAIL_ONE_WAY: u32 = 0x0F02;
const DETAIL_REGION: u32 = 0x0F03;

/// Number of 32-bit words in the OTP array.
pub const OTP_WORDS: u32 = OTP_BYTES / 4;

/// Claim bitmap word, mirrored from the firmware OTP map.
pub const CLAIM_WORD: u32 = 256;
/// Enable bitmap word, mirrored from the firmware OTP map.
pub const ENABLE_WORD: u32 = 257;

const DOMAIN_FLOOR_BASE: u32 = 128;
const DOMAIN_FLOOR_WORDS: u32 = 16;
const REGION_COUNT: u32 = 10;
const PROVISIONING_COMPLETE_BIT: u32 = 31;
const CLAIM_MASK: u32 = (1 << REGION_COUNT) - 1;
const ENABLE_MASK: u32 = CLAIM_MASK | (1 << PROVISIONING_COMPLETE_BIT);

/// One-way OTP/eFuse array double.
#[derive(Clone, Debug)]
pub struct SimOtp {
    words: [u32; OTP_WORDS as usize],
}

impl SimOtp {
    /// Creates a fully erased (all-zero) OTP array.
    pub const fn new() -> Self {
        Self {
            words: [0; OTP_WORDS as usize],
        }
    }

    /// Reads one OTP word.
    ///
    /// # Errors
    ///
    /// Rejects word indices outside the OTP array.
    pub fn read(&self, word_index: u32) -> Result<u32> {
        let index = usize::try_from(word_index).map_err(|_| Error::out_of_range(DETAIL_BOUNDS))?;
        self.words
            .get(index)
            .copied()
            .ok_or(Error::out_of_range(DETAIL_BOUNDS))
    }

    /// Burns `value` into one OTP word.
    ///
    /// Bits only go 0 -> 1: `value` must contain every bit already burned.
    /// Writes outside the claim/enable bitmap words require the containing
    /// region to be claimed and enabled.
    ///
    /// # Errors
    ///
    /// Rejects out-of-range words, requests that would clear a burned bit,
    /// control-plane bits outside the bitmap masks, and regions that are not
    /// claimed and enabled.
    pub fn burn(&mut self, word_index: u32, value: u32) -> Result<()> {
        let index = usize::try_from(word_index).map_err(|_| Error::out_of_range(DETAIL_BOUNDS))?;
        let current = self
            .words
            .get(index)
            .copied()
            .ok_or(Error::out_of_range(DETAIL_BOUNDS))?;
        if current & !value != 0 {
            return Err(Error::invalid_argument(DETAIL_ONE_WAY));
        }
        let new_bits = value & !current;
        if word_index == CLAIM_WORD && new_bits & !CLAIM_MASK != 0 {
            return Err(Error::invalid_argument(DETAIL_REGION));
        }
        if word_index == ENABLE_WORD && new_bits & !ENABLE_MASK != 0 {
            return Err(Error::invalid_argument(DETAIL_REGION));
        }
        if word_index != CLAIM_WORD && word_index != ENABLE_WORD {
            let region = region_bit(word_index)?;
            let bit = 1_u32 << region;
            let claimed = self.read(CLAIM_WORD)? & bit != 0;
            let enabled = self.read(ENABLE_WORD)? & bit != 0;
            if !claimed || !enabled {
                return Err(Error::invalid_state(DETAIL_REGION));
            }
        }
        let slot = self
            .words
            .get_mut(index)
            .ok_or(Error::out_of_range(DETAIL_BOUNDS))?;
        *slot |= value;
        Ok(())
    }
}

impl Default for SimOtp {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns the claim/enable region bit owning `word_index`.
fn region_bit(word_index: u32) -> Result<u32> {
    if word_index < DOMAIN_FLOOR_BASE {
        Ok(0)
    } else if word_index < CLAIM_WORD {
        Ok(1 + (word_index - DOMAIN_FLOOR_BASE) / DOMAIN_FLOOR_WORDS)
    } else if word_index <= ENABLE_WORD {
        Err(Error::invalid_argument(DETAIL_REGION))
    } else {
        Ok(REGION_COUNT - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim_and_enable(otp: &mut SimOtp, region: u32) -> Result<()> {
        let bit = 1_u32 << region;
        otp.burn(CLAIM_WORD, bit)?;
        otp.burn(ENABLE_WORD, bit)
    }

    #[test]
    fn burn_is_one_way_and_idempotent() -> Result<()> {
        let mut otp = SimOtp::new();
        claim_and_enable(&mut otp, 9)?;
        otp.burn(300, 0x0A5)?;
        assert_eq!(otp.read(300)?, 0x0A5);
        otp.burn(300, 0x1A5)?;
        assert_eq!(otp.read(300)?, 0x1A5);
        otp.burn(300, 0x1A5)?;
        assert_eq!(otp.read(300)?, 0x1A5);
        assert_eq!(
            otp.burn(300, 0x0A5),
            Err(Error::invalid_argument(DETAIL_ONE_WAY))
        );
        Ok(())
    }

    #[test]
    fn burn_requires_a_claimed_and_enabled_region() -> Result<()> {
        let mut otp = SimOtp::new();
        assert_eq!(otp.burn(300, 1), Err(Error::invalid_state(DETAIL_REGION)));
        otp.burn(CLAIM_WORD, 1 << 9)?;
        assert_eq!(otp.burn(300, 1), Err(Error::invalid_state(DETAIL_REGION)));
        otp.burn(ENABLE_WORD, 1 << 9)?;
        otp.burn(300, 1)?;
        assert_eq!(otp.read(300)?, 1);
        Ok(())
    }

    #[test]
    fn control_plane_bits_are_mask_limited() {
        let mut otp = SimOtp::new();
        assert_eq!(
            otp.burn(CLAIM_WORD, 1 << REGION_COUNT),
            Err(Error::invalid_argument(DETAIL_REGION))
        );
        assert_eq!(
            otp.burn(ENABLE_WORD, 1 << 30),
            Err(Error::invalid_argument(DETAIL_REGION))
        );
        assert!(
            otp.burn(ENABLE_WORD, 1 << PROVISIONING_COMPLETE_BIT)
                .is_ok()
        );
    }

    #[test]
    fn bounds_are_checked() {
        let mut otp = SimOtp::new();
        assert_eq!(otp.read(OTP_WORDS), Err(Error::out_of_range(DETAIL_BOUNDS)));
        assert_eq!(
            otp.burn(OTP_WORDS, 1),
            Err(Error::out_of_range(DETAIL_BOUNDS))
        );
    }
}
