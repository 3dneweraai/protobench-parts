//! The LM393 on a sensor board. It looks at the voltage of the sensor, which is
//! also on `AO`, against the one of its trimmer, and holds `DO` low on one side
//! of it. On the other it lets go, and the resistor of the board takes `DO` up.
//!
//! The legs of such a board are `VCC`, `GND`, `DO` and `AO`, in this order, and
//! it hears `AO` and `VCC` leave, in this order too. The second of its settings
//! is its trimmer.

use protobench_part::{Bench, Leg, Time};

const GND: Leg = Leg(1);
const DO: Leg = Leg(2);

/// What its output resists while it is low, in ohms.
const LOW: f64 = 50.0;
/// How far back `AO` comes before it lets go, in volts.
const HAIR: f64 = 0.02;
/// How much of a change of its supply is one.
const SAG: f64 = 0.05;

/// The comparator of a board.
#[derive(Debug, Default)]
pub struct Comparator {
    /// Whether it is when `AO` is over the trimmer that `DO` is low, and not
    /// when it is under.
    is_low_over: bool,
    is_fed: bool,
    is_low: bool,
}

impl Comparator {
    /// One that holds `DO` low while `AO` is under its trimmer.
    #[must_use]
    pub fn low_under() -> Self {
        Self::default()
    }

    /// One that holds `DO` low while `AO` is over its trimmer.
    #[must_use]
    pub fn low_over() -> Self {
        Self {
            is_low_over: true,
            ..Self::default()
        }
    }

    /// Power came, or went.
    pub fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        (self.is_fed, self.is_low) = (is_fed, false);
        // It looks at once, but with all that changed with its power.
        bench.wake_at(at);
    }

    /// Looks at the sensor again, and says what it would be told of next.
    pub fn looks(&mut self, bench: &mut Bench) {
        const ALL: f64 = f64::INFINITY;
        if !self.is_fed {
            bench.leaves(0, -ALL, ALL);
            bench.leaves(1, -ALL, ALL);
            bench.let_go(DO);
            return;
        }
        let (at, fed) = (bench.stands_at(0), bench.stands_at(1));
        let trimmer = bench.setting(1) * fed;
        let back = if self.is_low { HAIR } else { 0.0 };
        if self.is_low_over {
            self.is_low = at > trimmer - back;
        } else {
            self.is_low = at < trimmer + back;
        }
        match (self.is_low, self.is_low_over) {
            (true, true) => bench.leaves(0, trimmer - HAIR, ALL),
            (true, false) => bench.leaves(0, -ALL, trimmer + HAIR),
            (false, true) => bench.leaves(0, -ALL, trimmer),
            (false, false) => bench.leaves(0, trimmer, ALL),
        }
        bench.leaves(1, fed - SAG, fed + SAG);
        if self.is_low {
            bench.pull(DO, GND, LOW);
        } else {
            bench.let_go(DO);
        }
    }
}
