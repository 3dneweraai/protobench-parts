//! The older clock, a DS1307: a calendar with a battery of its own, and 56
//! bytes of memory. It works on 5 V only.

use hours::{Clock, ClockChip};
use protobench_part::{Bench, Part, Time, part};

/// The clock.
#[derive(Debug)]
pub struct Ds1307(Clock);

impl Part for Ds1307 {
    fn new(bench: &mut Bench) -> Self {
        Self(Clock::new(ClockChip::Ds1307, bench))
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

part!(Ds1307);
