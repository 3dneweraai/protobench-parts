//! A solenoid: a coil that pulls a plunger in against its spring.

use protobench_part::{Bench, Part, Span, part};

/// The voltages it pulls and lets go at: 4 V of the 6 it is made for, and with
/// the plunger in, far less.
const PULLS: f64 = 4.0;
const LETS_GO: f64 = 1.0;
/// How long the plunger takes from one end to the other, in seconds.
const STROKE: f64 = 0.02;
/// How far it goes. What is drawn slides by turning around a point a meter
/// away: 10 mm are so many degrees.
const WAY: f64 = 0.573;

/// The solenoid.
#[derive(Debug, Default)]
pub struct Solenoid {
    is_pulled: bool,
    /// How far in the plunger is, from 0 to 1.
    place: f64,
}

impl Part for Solenoid {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn pass(&mut self, bench: &mut Bench, span: Span, volts: f64) {
        self.is_pulled = volts.abs() > if self.is_pulled { LETS_GO } else { PULLS };
        let way = span.as_secs_f64() / STROKE;
        let goes = if self.is_pulled { way } else { -way };
        self.place = (self.place + goes).clamp(0.0, 1.0);
        bench.turns_to(self.place * WAY);
        bench.is_pulled(self.place > 0.9);
    }
}

part!(Solenoid);
