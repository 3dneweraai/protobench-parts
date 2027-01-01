//! A small motor, with a propeller.

use protobench_part::{Bench, Part, Span, part};

/// Its windings, in ohms, and how much of the voltage it gives back at full
/// speed: 250 mA to start and 70 mA to go on, at 5 V.
const WINDING: f64 = 20.0;
const FULL_SPIN: f64 = 0.72;
/// Seconds it takes to get up to speed, and turns a second at 5 V.
const INERTIA: f64 = 0.12;
const TURNS: f64 = 6.0;

/// The motor.
#[derive(Debug, Default)]
pub struct Motor {
    angle: f64,
    /// Between 0 and 1, how much of the voltage it makes against what feeds
    /// it.
    spin: f64,
}

impl Part for Motor {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn pass(&mut self, bench: &mut Bench, span: Span, volts: f64) {
        let seconds = span.as_secs_f64();
        let goal = if volts.abs() > 0.3 { FULL_SPIN } else { 0.0 };
        let before = self.spin;
        self.spin = before + (goal - before) * (seconds / INERTIA).min(1.0);
        let turns = volts / 5.0 * self.spin / FULL_SPIN * TURNS;
        self.angle = (self.angle + turns * seconds * 360.0).rem_euclid(360.0);
        bench.turns_to(self.angle);
        bench.spins_at(self.spin / FULL_SPIN);
        // Not for a hair of a change: each one solves the circuit.
        if (self.spin - before).abs() >= 1e-4 {
            bench.resists(0, WINDING / (1.0 - self.spin));
        }
    }
}

part!(Motor);
