//! A small fan of 5 V with no brushes: the electronics in it turn it one way
//! only, and take nothing when they are fed the wrong way round.

use protobench_part::{Bench, Part, Span, part};

/// The voltage it starts at, and the one it stops below.
const STARTS: f64 = 3.5;
const STOPS: f64 = 2.5;
/// What it is like to feed, in ohms: 0.16 A at 5 V at full speed, half as much
/// again to start, and the electronics alone while it stands still.
const RUNNING: f64 = 31.0;
const STARTING: f64 = 21.0;
const STILL: f64 = 1_000.0;
/// Backwards, its electronics are closed.
const BACKWARDS: f64 = 1e6;
/// Seconds it takes to get up to speed, and turns a second at 5 V. A real one
/// does a hundred, too many to be seen.
const INERTIA: f64 = 0.35;
const TURNS: f64 = 8.0;

/// The fan.
#[derive(Debug, Default)]
pub struct Fan {
    angle: f64,
    /// How fast it goes, of what it does at 5 V.
    speed: f64,
    is_driven: bool,
    /// What it was told to resist.
    ohms: f64,
}

impl Part for Fan {
    fn new(_: &mut Bench) -> Self {
        Self {
            ohms: STILL,
            ..Self::default()
        }
    }

    fn pass(&mut self, bench: &mut Bench, span: Span, volts: f64) {
        let seconds = span.as_secs_f64();
        self.is_driven = volts > if self.is_driven { STOPS } else { STARTS };
        let goal = if self.is_driven { volts / 5.0 } else { 0.0 };
        self.speed += (goal - self.speed) * (seconds / INERTIA).min(1.0);
        self.angle = (self.angle + self.speed * TURNS * seconds * 360.0).rem_euclid(360.0);
        bench.turns_to(self.angle);
        bench.spins_at(self.speed.min(1.0));
        let ohms = if self.is_driven {
            RUNNING + (STARTING - RUNNING) * (1.0 - self.speed / goal).clamp(0.0, 1.0)
        } else if volts < -0.5 {
            BACKWARDS
        } else {
            STILL
        };
        // Not for a hair of a change: each one solves the circuit.
        if (ohms - self.ohms).abs() > 1e-3 * self.ohms {
            self.ohms = ohms;
            bench.resists(0, ohms);
        }
    }
}

part!(Fan);
