//! A microphone and its amplifier. What it hears is a hum of 250 Hz, as loud as
//! a hand sets it; what it gives swings about the half of its supply.

use protobench_part::{Bench, Leg, Part, Span, Time, part};

const OUT: Leg = Leg(0);
const GND: Leg = Leg(1);
const VCC: Leg = Leg(2);
/// Its output, which it drives through little.
const OHMS: f64 = 100.0;
/// Steps of each turn of the hum, and how long each takes: 250 Hz in all.
const STEPS: u32 = 32;
const STEP: Span = Span::from_ns(125_000);

/// The board.
#[derive(Debug, Default)]
pub struct Microphone {
    is_fed: bool,
    step: u32,
}

impl Microphone {
    fn gives(&self, bench: &mut Bench) {
        let half = (bench.volts(VCC) - bench.volts(GND)) / 2.0;
        let turn = f64::from(self.step) / f64::from(STEPS) * core::f64::consts::TAU;
        // The loudest just fills its supply.
        let swing = bench.setting(0) * half * libm::sin(turn);
        bench.pull_above(OUT, GND, half + swing, OHMS);
    }
}

impl Part for Microphone {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn set(&mut self, bench: &mut Bench) {
        if self.is_fed {
            // In silence it slept.
            bench.wake_at(Time::ZERO);
        }
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.is_fed = is_fed;
        self.step = 0;
        if is_fed {
            self.wake(bench, at);
        } else {
            bench.let_go(OUT);
            bench.sleep();
        }
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.step = (self.step + 1) % STEPS;
        self.gives(bench);
        if bench.setting(0) > 0.0 {
            bench.wake_at(at + STEP);
        }
    }
}

part!(Microphone);
