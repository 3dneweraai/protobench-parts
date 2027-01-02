//! A holder with 2 alkaline AA cells.

use battery::{Battery, Make};
use protobench_part::{Bench, Leg, Part, Time, part};

/// Two alkaline AA cells, in line.
const MAKE: Make = Make {
    volts: [0.9, 1.15, 1.25, 1.33, 1.43, 1.6],
    cells: 2.0,
    ohms: 0.3,
    tires: 5.0,
};

/// The battery.
#[derive(Debug)]
pub struct TwoCells(Battery);

impl Part for TwoCells {
    fn new(_: &mut Bench) -> Self {
        Self(Battery::new(MAKE))
    }

    fn set(&mut self, bench: &mut Bench) {
        self.0.feeds(bench);
    }

    fn held(&mut self, bench: &mut Bench, at: Time, _: Leg, is_held: bool) {
        self.0.held(bench, at, is_held);
    }

    fn wake(&mut self, bench: &mut Bench, _: Time) {
        self.0.feeds(bench);
    }
}

part!(TwoCells);
