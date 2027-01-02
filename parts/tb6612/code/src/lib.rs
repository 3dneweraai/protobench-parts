//! The TB6612FNG on its small board: two motors, each with two inputs that say
//! which way and one that says how much of the time. Its outputs are of
//! field-effect transistors, which keep next to nothing for themselves.

use bridge::{Bridge, Keeps, Make, To};
use protobench_part::{Bench, Leg, Part, Span, Time, part};

/// The supply of the motors.
const MOTORS: Leg = Leg(0);
const GND: Leg = Leg(2);
/// The two ends of each motor.
const OUTPUTS: [Leg; 4] = [Leg(3), Leg(4), Leg(6), Leg(5)];
/// What says which way each goes, and for how much of the time.
const WAYS: [[Leg; 2]; 2] = [[Leg(13), Leg(14)], [Leg(11), Leg(10)]];
const SHARES: [Leg; 2] = [Leg(15), Leg(9)];
/// Asleep while it is low, as it is with nothing on it.
const STBY: Leg = Leg(12);

/// By its datasheet, half an ohm for the two sides together.
const SIDE: Keeps = Keeps {
    volts: 0.0,
    ohms: 0.25,
};
const MAKE: Make = Make {
    supply: MOTORS,
    ground: GND,
    high: SIDE,
    low: SIDE,
};

/// The board.
#[derive(Debug)]
pub struct Tb6612 {
    is_fed: bool,
    bridge: Bridge<4>,
}

/// Where the two ends of a motor go, by the two inputs of its way and by
/// whether it is its time.
fn ends(ways: [bool; 2], is_time: bool) -> [To; 2] {
    match (ways, is_time) {
        // Left to run on.
        ([false, false], _) => [To::Off; 2],
        ([true, false], true) => [To::High, To::Low],
        ([false, true], true) => [To::Low, To::High],
        // Both ends together: it is held back.
        _ => [To::Low; 2],
    }
}

impl Tb6612 {
    fn goes(&mut self, bench: &mut Bench, at: Time) {
        let is_on = self.is_fed && bench.is_high(MOTORS) && bench.is_high(STBY);
        let [a, b] = [0, 1].map(|n| {
            if is_on {
                let ways = WAYS[n].map(|leg| bench.is_high(leg));
                ends(ways, bench.is_high(SHARES[n]))
            } else {
                [To::Off; 2]
            }
        });
        self.bridge.go(bench, at, [a[0], a[1], b[0], b[1]]);
    }
}

impl Part for Tb6612 {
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

    fn pass(&mut self, bench: &mut Bench, span: Span, volts: f64) {
        self.bridge.pass(bench, span, volts, 0.0001);
    }
}

part!(Tb6612);
