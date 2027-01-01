//! A Hall sensor that is on or off, an A3144: the south pole of a magnet in
//! front of it joins its output to ground.

use protobench_part::{Bench, Leg, Part, Time, part};

const GND: Leg = Leg(1);
const OUT: Leg = Leg(2);

/// The field it closes at, in millitesla, and the one it opens again below.
const CLOSES: f64 = 20.0;
const OPENS: f64 = 15.0;
/// What its output resists while it is closed, in ohms: 0.15 V at 20 mA.
const CLOSED: f64 = 7.0;

/// The sensor.
#[derive(Debug, Default)]
pub struct Hall {
    is_closed: bool,
}

impl Hall {
    fn feels(&mut self, bench: &mut Bench) {
        let field = bench.setting(0);
        self.is_closed = field >= if self.is_closed { OPENS } else { CLOSES };
        if self.is_closed {
            bench.pull(OUT, GND, CLOSED);
        } else {
            bench.let_go(OUT);
        }
    }
}

impl Part for Hall {
    fn new(bench: &mut Bench) -> Self {
        let mut hall = Self::default();
        hall.feels(bench);
        hall
    }

    fn set(&mut self, bench: &mut Bench) {
        self.feels(bench);
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, _: bool) {
        self.is_closed = false;
        self.feels(bench);
    }
}

part!(Hall);
