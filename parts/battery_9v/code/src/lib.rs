//! A 9 V alkaline battery.

use battery::{Battery, Make};
use protobench_part::{Bench, Leg, Part, Time, part};

/// Six small alkaline cells, in line.
const MAKE: Make = Make {
    volts: [0.9, 1.15, 1.25, 1.33, 1.43, 1.6],
    cells: 6.0,
    ohms: 1.7,
    tires: 6.0,
};

/// The battery.
#[derive(Debug)]
pub struct NineVolts(Battery);

impl Part for NineVolts {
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

part!(NineVolts);
