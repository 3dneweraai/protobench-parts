//! The colour display of 2.2 inches, 240 by 320 dots, with an ILI9341 that
//! drives it.

use protobench_part::{Bench, Leg, Part, Span, Time, part};
use tft::{Chip, Tft};

const VCC: Leg = Leg(0);
const GND: Leg = Leg(1);
const RESET: Leg = Leg(3);
const DC: Leg = Leg(4);
const LED: Leg = Leg(7);

/// What opens the transistor of its light, through 1 kΩ, in volts.
const OPEN: f64 = 0.9;
/// What its light takes to shine, in volts.
const LEAST: f64 = 2.8;
/// What the board stands for between its power and the ground with the light on,
/// which takes some 80 mA, and with it off, in ohms.
const LIT: f64 = 60.0;
const UNLIT: f64 = 2_500.0;

/// It held as its board names its legs, its picture is upright as the libraries
/// start it.
const CHIP: Chip = Chip {
    across: 240,
    down: 320,
    begins_at_the_top: true,
    is_blue_first: true,
    has_12_bits: false,
};

/// The display.
pub struct Display {
    tft: Tft,
    is_lit: bool,
}

impl Part for Display {
    fn new(_: &mut Bench) -> Self {
        Self {
            tft: Tft::new(CHIP),
            is_lit: true,
        }
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.tft.fed(bench, at, is_fed && bench.is_high(RESET));
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        self.tft.held(at, !bench.is_high(RESET));
    }

    fn swap(&mut self, bench: &mut Bench, at: Time, word: u16) -> u16 {
        let is_data = bench.is_high(DC);
        self.tft.take(bench, at, word.to_le_bytes()[0], is_data);
        0xffff
    }

    fn pass(&mut self, bench: &mut Bench, span: Span, _: f64) {
        // Its leg only opens a transistor: the light takes its current from
        // the power of the board.
        let over = |leg| bench.volts(leg) - bench.volts(GND);
        let is_lit = over(LED) > OPEN && over(VCC) > LEAST;
        if is_lit != self.is_lit {
            self.is_lit = is_lit;
            bench.resists(0, if is_lit { LIT } else { UNLIT });
        }
        self.tft.shines(bench, span, if is_lit { 1.0 } else { 0.0 });
    }
}

part!(Display);
