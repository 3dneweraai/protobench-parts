//! A cell of lithium polymer, of 3.7 V.

use battery::{Battery, Make};
use protobench_part::{Bench, Leg, Part, Time, part};

/// One cell of lithium polymer, with its protection board in line.
const MAKE: Make = Make {
    volts: [3.0, 3.62, 3.73, 3.82, 3.97, 4.2],
    cells: 1.0,
    ohms: 0.1,
    tires: 3.0,
};

/// The battery.
#[derive(Debug)]
pub struct Lipo(Battery);

impl Part for Lipo {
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

part!(Lipo);
