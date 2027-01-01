//! The L293D: four outputs, each where its input is, in two pairs that are
//! turned off together. A motor between the two of a pair turns either way.
//!
//! Its outputs are of plain transistors, two on the way, so that a motor gets
//! some two volts less than its supply.

use bridge::{Bridge, Keeps, Make, To};
use protobench_part::{Bench, Leg, Part, Span, Time, part};

/// What turns each pair on.
const ENABLES: [Leg; 2] = [Leg(0), Leg(8)];
/// What takes each output up, and the outputs.
const INPUTS: [Leg; 4] = [Leg(1), Leg(6), Leg(9), Leg(14)];
const OUTPUTS: [Leg; 4] = [Leg(2), Leg(5), Leg(10), Leg(13)];
/// The supply of the motors.
const MOTORS: Leg = Leg(7);

/// By its datasheet, 1.4 V and 1.2 V at 0.6 A.
const MAKE: Make = Make {
    supply: MOTORS,
    ground: Leg(3),
    high: Keeps {
        volts: 0.9,
        ohms: 0.83,
    },
    low: Keeps {
        volts: 0.7,
        ohms: 0.83,
    },
};

/// The chip.
#[derive(Debug)]
pub struct L293d {
    is_fed: bool,
    bridge: Bridge<4>,
}

impl L293d {
    fn goes(&mut self, bench: &mut Bench, at: Time) {
        let is_on = self.is_fed && bench.is_high(MOTORS);
        let to = std::array::from_fn(|n| {
            if !is_on || !bench.is_high(ENABLES[n / 2]) {
                To::Off
            } else if bench.is_high(INPUTS[n]) {
                To::High
            } else {
                To::Low
            }
        });
        self.bridge.go(bench, at, to);
    }
}

impl Part for L293d {
    fn new(_: &mut Bench) -> Self {
        Self {
            is_fed: false,
            bridge: Bridge::new(MAKE, OUTPUTS),
        }
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.is_fed = is_fed;
        self.goes(bench, at);
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        self.goes(bench, at);
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.bridge.wake(bench, at);
    }

    fn pass(&mut self, bench: &mut Bench, span: Span, volts: f64) {
        self.bridge.pass(bench, span, volts, 0.002);
    }
}

part!(L293d);
