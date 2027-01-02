//! A coin cell of lithium, CR2032.

use battery::{Battery, Make};
use protobench_part::{Bench, Leg, Part, Time, part};

/// One cell of lithium, which holds its voltage almost to the end.
const MAKE: Make = Make {
    volts: [2.0, 2.75, 2.87, 2.93, 2.98, 3.2],
    cells: 1.0,
    ohms: 15.0,
    tires: 7.0,
};

/// The battery.
#[derive(Debug)]
pub struct Coin(Battery);

impl Part for Coin {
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

part!(Coin);
