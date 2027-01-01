//! The colour display of 1.8 inches, 128 by 160 dots, with an ST7735S that
//! drives it.

use protobench_part::{Bench, Leg, Part, Span, Time, part};
use tft::{Chip, Tft};

const GND: Leg = Leg(1);
const RESET: Leg = Leg(3);
const A0: Leg = Leg(4);
const LED: Leg = Leg(7);

/// It held as its board names its legs, its picture is upright as the libraries
/// start it.
const CHIP: Chip = Chip {
    across: 128,
    down: 160,
    begins_at_the_top: false,
    is_blue_first: false,
    has_12_bits: true,
};

/// The display.
pub struct Display(Tft);

impl Part for Display {
    fn new(_: &mut Bench) -> Self {
        Self(Tft::new(CHIP))
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.0.fed(bench, at, is_fed && bench.is_high(RESET));
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        self.0.held(at, !bench.is_high(RESET));
    }

    fn swap(&mut self, bench: &mut Bench, at: Time, word: u16) -> u16 {
        let is_data = bench.is_high(A0);
        self.0.take(bench, at, word.to_le_bytes()[0], is_data);
        0xffff
    }

    fn pass(&mut self, bench: &mut Bench, span: Span, _: f64) {
        // It shines with no power on the rest of it too.
        let volts = bench.volts(LED) - bench.volts(GND);
        self.0.lights(bench, span, volts);
    }
}

part!(Display);
