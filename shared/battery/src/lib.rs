//! What every battery does. It is not a source of so many volts: what it gives
//! falls as it is used up, and falls again under a load, the more so the older
//! it is. That is why a tired one reads well on a meter and then does not turn
//! a motor.
//!
//! Its volts are from its own −, which is nowhere until something holds it.

use protobench_part::{Bench, Leg, Time};

/// Its positive side, and the other.
const PLUS: Leg = Leg(0);
const MINUS: Leg = Leg(1);
/// Its − this far from the ground of the board is joined to something else.
const ASTRAY: f64 = 1.0;

/// How one kind of battery is made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Make {
    /// What one cell gives with nothing on it, from used up to just charged,
    /// each a fifth of its charge from the next.
    pub volts: [f64; 6],
    /// How many cells there are in it, one after the other.
    pub cells: f64,
    /// What it is like to pull at it, in ohms: all of it, when new.
    pub ohms: f64,
    /// How many times that it gets to when used up.
    pub tires: f64,
}

impl Make {
    /// What it gives with nothing on it, with so much of its charge left, from
    /// 0 to 1.
    #[must_use]
    pub fn gives(&self, charge: f64) -> f64 {
        let along = charge.clamp(0.0, 1.0) * 5.0;
        let mut from = 0;
        while from < 4 && along > [1.0, 2.0, 3.0, 4.0][from] {
            from += 1;
        }
        let part = along - [0.0, 1.0, 2.0, 3.0, 4.0][from];
        let [low, high] = [self.volts[from], self.volts[from + 1]];
        (low + (high - low) * part) * self.cells
    }

    /// What it is like to pull at it then, in ohms.
    #[must_use]
    pub fn resists(&self, charge: f64) -> f64 {
        let used = 1.0 - charge.clamp(0.0, 1.0);
        self.ohms * (1.0 + (self.tires - 1.0) * used * used)
    }
}

/// A battery on the bench. Its one setting is how much of its charge is left.
#[derive(Debug)]
pub struct Battery {
    make: Make,
    /// Whether something holds its −.
    is_held: bool,
}

impl Battery {
    /// One of this make.
    #[must_use]
    pub fn new(make: Make) -> Self {
        Self {
            make,
            is_held: false,
        }
    }

    /// Its − was joined to something, or let go.
    pub fn held(&mut self, bench: &mut Bench, at: Time, is_held: bool) {
        // It looks at it at once, with all that changed with it.
        self.is_held = is_held;
        bench.wake_at(at);
    }

    /// Gives what it has by now.
    pub fn feeds(&self, bench: &mut Bench) {
        bench.leaves(0, -ASTRAY, ASTRAY);
        if self.is_held && bench.volts(MINUS).abs() <= ASTRAY {
            let charge = bench.setting(0);
            let (volts, ohms) = (self.make.gives(charge), self.make.resists(charge));
            bench.pull_above(PLUS, MINUS, volts, ohms);
        } else {
            bench.let_go(PLUS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Make;

    const ALKALINE: Make = Make {
        volts: [0.9, 1.15, 1.25, 1.33, 1.43, 1.6],
        cells: 6.0,
        ohms: 1.7,
        tires: 6.0,
    };

    #[test]
    fn it_gives_less_the_more_it_was_used() {
        assert!((ALKALINE.gives(1.0) - 9.6).abs() < 1e-9);
        assert!((ALKALINE.gives(0.0) - 5.4).abs() < 1e-9);
        assert!((ALKALINE.gives(0.5) - 6.0 * 1.29).abs() < 1e-9);
        let mut last = ALKALINE.gives(0.0);
        for hundredth in 1..=100 {
            let now = ALKALINE.gives(f64::from(hundredth) / 100.0);
            assert!(now > last, "{hundredth}: {last} to {now}");
            last = now;
        }
    }

    #[test]
    fn a_used_one_is_harder_to_pull_at() {
        assert!((ALKALINE.resists(1.0) - 1.7).abs() < 1e-9);
        assert!((ALKALINE.resists(0.0) - 10.2).abs() < 1e-9);
    }
}
