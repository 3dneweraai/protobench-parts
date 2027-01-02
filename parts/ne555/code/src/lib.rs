//! An NE555. Its comparators, its three resistors and its outputs are data, in
//! `part.json`: what is here is the memory between them.

use protobench_part::{Bench, Leg, Part, Time, part};

const GND: Leg = Leg(0);
const RESET: Leg = Leg(3);
const VCC: Leg = Leg(7);
/// The points inside, which come after the legs: the capacitor went over two
/// thirds of the supply, it went under a third of it, and what the outputs go by.
const OVER: Leg = Leg(9);
const UNDER: Leg = Leg(10);
const ON: Leg = Leg(11);

/// The chip.
#[derive(Debug, Default)]
pub struct Timer {
    is_on: bool,
}

impl Timer {
    fn goes(&mut self, bench: &mut Bench) {
        self.is_on = if !bench.is_high(RESET) {
            false
        } else if bench.is_high(UNDER) {
            // Both at once: the one that turns it on wins.
            true
        } else {
            self.is_on && !bench.is_high(OVER)
        };
        bench.pull(ON, if self.is_on { VCC } else { GND }, 1000.0);
    }
}

impl Part for Timer {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, _: bool) {
        self.is_on = false;
        self.goes(bench);
    }

    fn heard(&mut self, bench: &mut Bench, _: Time) {
        self.goes(bench);
    }
}

part!(Timer);
