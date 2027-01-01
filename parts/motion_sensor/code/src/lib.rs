//! A motion sensor, an HC-SR501: its output goes high as something warm moves
//! in front of it, and stays so for a while.

use protobench_part::{Bench, Leg, Part, Span, Time, part};

const VCC: Leg = Leg(0);
const OUT: Leg = Leg(1);
const GND: Leg = Leg(2);

/// The least it works with, in volts.
const LEAST: f64 = 4.0;
/// What its output is at while it sees something move, in volts, and what it
/// resists, in ohms.
const SEES: f64 = 3.3;
const OUTPUT: f64 = 1_000.0;
/// How often it looks.
const EVERY: Span = Span::from_ms(10);
/// How long it stays high after the last movement: the shortest its screw
/// sets.
const HOLD: Span = Span::from_ms(2_500);

/// The sensor.
#[derive(Debug, Default)]
pub struct Motion {
    /// Until when its output stays high.
    until: Option<Time>,
}

impl Part for Motion {
    fn new(bench: &mut Bench) -> Self {
        bench.wake_at(Time::ZERO);
        Self::default()
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        bench.wake_at(at + EVERY);
        let is_fed = bench.volts(VCC) - bench.volts(GND) > LEAST;
        if is_fed && bench.setting(0) > 0.5 {
            self.until = Some(at + HOLD);
        }
        self.until = self.until.filter(|until| is_fed && *until > at);
        if is_fed {
            let above = if self.until.is_some() { SEES } else { 0.0 };
            bench.pull_above(OUT, GND, above, OUTPUT);
        } else {
            bench.let_go(OUT);
        }
    }
}

part!(Motion);
