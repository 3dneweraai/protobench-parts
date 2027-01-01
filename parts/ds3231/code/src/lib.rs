//! The good clock, a DS3231: a calendar with a battery of its own and its
//! crystal inside, two alarms and how warm it is. Its other wave, of 32 768 a
//! second, is not simulated: nothing here moves that leg.

use hours::{Clock, ClockChip};
use protobench_part::{Bench, Part, Time, part};

/// The clock.
#[derive(Debug)]
pub struct Ds3231(Clock);

impl Part for Ds3231 {
    fn new(bench: &mut Bench) -> Self {
        Self(Clock::new(ClockChip::Ds3231, bench))
    }

    fn set(&mut self, bench: &mut Bench) {
        self.0.hand(bench);
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.0.fed(bench, at, is_fed);
    }

    fn called(&mut self, bench: &mut Bench, at: Time, reads: bool) {
        self.0.called(bench, at, reads);
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        self.0.take(bench, at, byte);
        true
    }

    fn give(&mut self, bench: &mut Bench, at: Time) -> u8 {
        self.0.give(bench, at)
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.0.wake(bench, at);
    }
}

part!(Ds3231);
