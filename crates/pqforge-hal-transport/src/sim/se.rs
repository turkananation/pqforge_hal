//! Simulated secure element.
//!
//! Mirrors the firmware `ISecureElement` counter contract: one monotonic
//! counter per domain, a one-way OTP floor per domain, and a sticky rollback
//! latch. A counter below its floor, or an attempt to move a counter
//! backwards, latches the SE and every later operation fails closed until
//! reset. The `SE_*` register block in `register_schema.toml` is the hardware
//! interface; this type is the behavioral double behind it.

use pqforge_hal_regs::regs::{
    SE_DOMAIN_COUNT, SE_STATUS_PRESENT, SE_STATUS_READY, SE_STATUS_ROLLBACK_LATCHED,
};
use pqforge_hal_regs::{Error, Result};

const DETAIL_ABSENT: u32 = 0x1001;
const DETAIL_DOMAIN: u32 = 0x1002;
const DETAIL_LATCHED: u32 = 0x1003;
const DETAIL_ROLLBACK: u32 = 0x1004;
const DETAIL_FLOOR: u32 = 0x1005;

const DOMAINS: usize = SE_DOMAIN_COUNT as usize;

/// Behavioral secure-element double.
#[derive(Clone, Debug)]
pub struct SimSecureElement {
    present: bool,
    counters: [u32; DOMAINS],
    otp_floors: [u32; DOMAINS],
    rollback_latched: bool,
    last_error: u32,
}

impl SimSecureElement {
    /// Creates a present, ready SE with zeroed counters and floors.
    pub const fn new() -> Self {
        Self {
            present: true,
            counters: [0; DOMAINS],
            otp_floors: [0; DOMAINS],
            rollback_latched: false,
            last_error: 0,
        }
    }

    /// Sets whether the peripheral is present; only a simulation may do this.
    pub fn set_present(&mut self, present: bool) {
        self.present = present;
    }

    /// Returns whether the rollback latch is set.
    pub const fn rollback_latched(&self) -> bool {
        self.rollback_latched
    }

    /// Returns the status code of the last operation; zero after success.
    pub const fn last_error(&self) -> u32 {
        self.last_error
    }

    /// Records the outcome of one operation in the SE error register.
    pub fn record<T>(&mut self, result: Result<T>) -> Result<T> {
        self.last_error = match result {
            Ok(_) => 0,
            Err(error) => error.status() as u32,
        };
        result
    }

    /// Reads `SE_STATUS` bits, or fails when the SE is absent.
    ///
    /// # Errors
    ///
    /// Returns an unsupported error when no secure element is present.
    pub fn status(&self) -> Result<u8> {
        if !self.present {
            return Err(Error::unsupported(DETAIL_ABSENT));
        }
        let mut bits = SE_STATUS_PRESENT;
        if self.rollback_latched {
            bits |= SE_STATUS_ROLLBACK_LATCHED;
        } else {
            bits |= SE_STATUS_READY;
        }
        u8::try_from(bits).map_err(|_| Error::internal(DETAIL_ABSENT))
    }

    /// Reads one domain counter.
    ///
    /// # Errors
    ///
    /// Rejects an absent SE, a domain at or above `SE_DOMAIN_COUNT`, a
    /// latched SE, and a counter below its OTP floor (which latches).
    pub fn counter_read(&mut self, domain: u8) -> Result<u32> {
        let index = self.domain_index(domain)?;
        self.check_operational()?;
        self.check_floor(index)?;
        self.counter(index)
    }

    /// Advances one domain counter to `target`, never backwards.
    ///
    /// A target below the current counter is a rollback attempt: the SE
    /// latches and the operation fails.
    ///
    /// # Errors
    ///
    /// Rejects an absent SE, a domain at or above `SE_DOMAIN_COUNT`, a
    /// latched SE, a counter below its OTP floor (which latches), and a
    /// decreasing target (which latches).
    pub fn counter_advance(&mut self, domain: u8, target: u32) -> Result<u32> {
        let index = self.domain_index(domain)?;
        self.check_operational()?;
        self.check_floor(index)?;
        let current = self.counter(index)?;
        if target < current {
            self.rollback_latched = true;
            return Err(Error::invalid_state(DETAIL_ROLLBACK));
        }
        let slot = self
            .counters
            .get_mut(index)
            .ok_or(Error::internal(DETAIL_DOMAIN))?;
        *slot = target;
        Ok(target)
    }

    /// Raises one domain OTP floor; floors never decrease.
    ///
    /// # Errors
    ///
    /// Rejects an absent SE, a domain at or above `SE_DOMAIN_COUNT`, a
    /// latched SE, and a floor below the current floor.
    pub fn set_otp_floor(&mut self, domain: u8, floor: u32) -> Result<()> {
        let index = self.domain_index(domain)?;
        self.check_operational()?;
        let current = self
            .otp_floors
            .get(index)
            .copied()
            .ok_or(Error::internal(DETAIL_DOMAIN))?;
        if floor < current {
            return Err(Error::invalid_state(DETAIL_FLOOR));
        }
        let slot = self
            .otp_floors
            .get_mut(index)
            .ok_or(Error::internal(DETAIL_DOMAIN))?;
        *slot = floor;
        Ok(())
    }

    fn domain_index(&self, domain: u8) -> Result<usize> {
        if !self.present {
            return Err(Error::unsupported(DETAIL_ABSENT));
        }
        if u32::from(domain) >= SE_DOMAIN_COUNT {
            return Err(Error::invalid_argument(DETAIL_DOMAIN));
        }
        Ok(usize::from(domain))
    }

    fn check_operational(&self) -> Result<()> {
        if self.rollback_latched {
            return Err(Error::invalid_state(DETAIL_LATCHED));
        }
        Ok(())
    }

    fn check_floor(&mut self, index: usize) -> Result<()> {
        let counter = self
            .counters
            .get(index)
            .copied()
            .ok_or(Error::internal(DETAIL_DOMAIN))?;
        let floor = self
            .otp_floors
            .get(index)
            .copied()
            .ok_or(Error::internal(DETAIL_DOMAIN))?;
        if counter < floor {
            self.rollback_latched = true;
            return Err(Error::invalid_state(DETAIL_ROLLBACK));
        }
        Ok(())
    }

    fn counter(&self, index: usize) -> Result<u32> {
        self.counters
            .get(index)
            .copied()
            .ok_or(Error::internal(DETAIL_DOMAIN))
    }
}

impl Default for SimSecureElement {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_are_monotonic_and_a_decrease_latches() -> Result<()> {
        let mut se = SimSecureElement::new();
        assert_eq!(se.counter_read(0)?, 0);
        assert_eq!(se.counter_advance(0, 7)?, 7);
        assert_eq!(se.counter_advance(0, 7)?, 7);
        assert_eq!(se.counter_read(0)?, 7);
        assert!(se.counter_advance(0, 6).is_err());
        assert!(se.rollback_latched());
        assert!(se.counter_read(0).is_err());
        assert!(se.counter_advance(0, 8).is_err());
        Ok(())
    }

    #[test]
    fn domains_are_limited_to_the_register_contract() {
        let mut se = SimSecureElement::new();
        assert!(se.counter_read(4).is_ok());
        assert!(se.counter_read(5).is_err());
        assert!(se.counter_advance(5, 1).is_err());
        assert!(se.set_otp_floor(5, 1).is_err());
    }

    #[test]
    fn otp_floor_is_one_way_and_a_lower_counter_latches() -> Result<()> {
        let mut se = SimSecureElement::new();
        se.set_otp_floor(1, 3)?;
        assert!(se.set_otp_floor(1, 2).is_err());
        assert!(!se.rollback_latched());
        assert!(se.counter_read(1).is_err());
        assert!(se.rollback_latched());
        assert!(se.set_otp_floor(1, 4).is_err());
        let status = se.status()?;
        assert_eq!(
            status & (SE_STATUS_ROLLBACK_LATCHED as u8),
            SE_STATUS_ROLLBACK_LATCHED as u8
        );
        assert_eq!(status & (SE_STATUS_READY as u8), 0);
        Ok(())
    }

    #[test]
    fn the_error_register_tracks_the_last_operation() -> Result<()> {
        let mut se = SimSecureElement::new();
        let read = se.counter_read(0);
        assert_eq!(se.record(read), Ok(0));
        assert_eq!(se.last_error(), 0);
        let advanced = se.counter_advance(0, 1);
        assert_eq!(se.record(advanced), Ok(1));
        let rolled_back = se.counter_advance(0, 0);
        assert!(se.record(rolled_back).is_err());
        assert_ne!(se.last_error(), 0);
        Ok(())
    }

    #[test]
    fn an_absent_secure_element_never_succeeds() {
        let mut se = SimSecureElement::new();
        se.set_present(false);
        assert_eq!(se.status(), Err(Error::unsupported(DETAIL_ABSENT)));
        assert_eq!(se.counter_read(0), Err(Error::unsupported(DETAIL_ABSENT)));
        assert_eq!(
            se.counter_advance(0, 1),
            Err(Error::unsupported(DETAIL_ABSENT))
        );
        assert_eq!(
            se.set_otp_floor(0, 1),
            Err(Error::unsupported(DETAIL_ABSENT))
        );
    }
}
