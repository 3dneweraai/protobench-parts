//! A vibration motor the size of a coin: a small motor with a weight that is
//! off center. What is seen of it is that it shakes.

use protobench_part::{Bench, Part, Span, part};

/// Its winding, in ohms, and how much of the voltage it gives back at full
/// speed: 110 mA to start and 75 mA to go on, at 3 V.
const WINDING: f64 = 27.0;
const FULL_SPIN: f64 = 0.325;
/// The voltage it starts at, and the one it stops below.
const STARTS: f64 = 2.3;
const STOPS: f64 = 1.0;
/// Seconds it takes to get up to speed.
const INERTIA: f64 = 0.05;
/// Turns a second at 3 V. A real one does 200, too many to be seen.
const TURNS: f64 = 17.0;

/// The motor.
#[derive(Debug, Default)]
pub struct Vibration {
    angle: f64,
    /// Between 0 and 1, how much of the voltage it makes against what feeds
    /// it.
    spin: f64,
}

impl Part for Vibration {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn pass(&mut self, bench: &mut Bench, span: Span, volts: f64) {
        let seconds = span.as_secs_f64();
        let least = if self.spin > 0.05 { STOPS } else { STARTS };
        let goal = if volts.abs() > least { FULL_SPIN } else { 0.0 };
        let before = self.spin;
        self.spin = before + (goal - before) * (seconds / INERTIA).min(1.0);
        let turns = volts / 3.0 * self.spin / FULL_SPIN * TURNS;
        self.angle = (self.angle + turns * seconds * 360.0).rem_euclid(360.0);
        bench.turns_to(self.angle);
        bench.spins_at(self.spin / FULL_SPIN);
        // Not for a hair of a change: each one solves the circuit.
        if (self.spin - before).abs() >= 1e-4 {
            bench.resists(0, WINDING / (1.0 - self.spin));
        }
    }
}

part!(Vibration);
