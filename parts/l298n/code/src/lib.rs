//! The L298N on the red board it is sold on: two motors, each between two
//! outputs that go where their inputs are, and turned off by a third.
//!
//! The board has a regulator that makes the 5 V of the chip out of the supply
//! of the motors, and small caps that join pins two by two: one turns that
//! regulator on, and two more hold each motor on for good. Each is there or
//! not, as on a real one.

use bridge::{Bridge, Keeps, Make, To};
use protobench_part::{Bench, Leg, Part, Span, Time, part};

/// Its screws: the supply of the motors, ground, and the 5 V.
const MOTORS: Leg = Leg(10);
const GND: Leg = Leg(9);
const FIVE: Leg = Leg(8);
/// What turns each motor on.
const ENABLES: [Leg; 2] = [Leg(7), Leg(2)];
/// What takes each output up, and the outputs.
const INPUTS: [Leg; 4] = [Leg(6), Leg(5), Leg(4), Leg(3)];
const OUTPUTS: [Leg; 4] = [Leg(12), Leg(11), Leg(1), Leg(0)];

/// Its choices, each 0 with the cap on: that of both motors, and that of the
/// 5 V.
const HOLDS: usize = 0;
const MAKES: usize = 1;
/// What its regulator gives, what it needs above that, and what it is like to
/// pull at it, in ohms.
const REGULATED: f64 = 5.0;
const DROP: f64 = 2.0;
const REGULATOR: f64 = 0.2;
/// What the chip itself takes, and what the regulator does, in amperes.
const IDLE: f64 = 0.018;
/// A cap, in ohms.
const CAP: f64 = 0.05;
/// What the voltage of the motors leaves, after the four outputs.
const SUPPLY: usize = 4;

/// By its datasheet, 1.35 V and 1.2 V at 1 A, and 2 V and 1.7 V at 2 A.
const MAKE: Make = Make {
    supply: MOTORS,
    ground: GND,
    high: Keeps {
        volts: 0.85,
        ohms: 0.5,
    },
    low: Keeps {
        volts: 0.75,
        ohms: 0.45,
    },
};

/// The board.
#[derive(Debug)]
pub struct L298n {
    bridge: Bridge<4>,
    /// What its regulator gives now, in volts, if it does.
    gives: Option<f64>,
}

impl L298n {
    /// What the regulator gives, by what it is fed. It is told again once that
    /// is something else.
    fn regulates(&mut self, bench: &mut Bench) {
        const ALL: f64 = f64::INFINITY;
        let full = REGULATED + DROP;
        let fed = bench.stands_at(SUPPLY);
        let gives = (bench.chosen(MAKES) == 0 && fed > DROP).then(|| (fed - DROP).min(REGULATED));
        if bench.chosen(MAKES) != 0 {
            bench.leaves(SUPPLY, -ALL, ALL);
        } else if fed >= full {
            bench.leaves(SUPPLY, full, ALL);
        } else if fed > DROP {
            bench.leaves(SUPPLY, fed - 0.1, fed + 0.1);
        } else {
            bench.leaves(SUPPLY, -ALL, DROP);
        }
        if gives == self.gives {
            return;
        }
        self.gives = gives;
        match gives {
            Some(volts) => bench.pull_above(FIVE, GND, volts, REGULATOR),
            None => bench.let_go(FIVE),
        }
    }

    fn goes(&mut self, bench: &mut Bench, at: Time) {
        let is_on = bench.is_high(MOTORS) && bench.is_high(FIVE);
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

    /// What the regulator gives out, in amperes.
    fn regulated(&self, bench: &Bench) -> f64 {
        let gives = self
            .gives
            .map(|volts| (volts - bench.volts(FIVE)) / REGULATOR);
        gives.unwrap_or(0.0).max(0.0)
    }
}

impl Part for L298n {
    fn new(bench: &mut Bench) -> Self {
        if bench.chosen(HOLDS) == 0 {
            for leg in ENABLES {
                bench.pull(leg, FIVE, CAP);
            }
        }
        bench.wake_at(Time::ZERO);
        Self {
            bridge: Bridge::new(MAKE, OUTPUTS),
            gives: None,
        }
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        self.goes(bench, at);
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.regulates(bench);
        self.bridge.wake(bench, at);
    }

    fn pass(&mut self, bench: &mut Bench, span: Span, volts: f64) {
        let more = IDLE + self.regulated(bench);
        self.bridge.pass(bench, span, volts, more);
    }
}

part!(L298n);
