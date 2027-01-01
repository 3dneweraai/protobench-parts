//! The CD4511: lights the bars of a digit by a number from 0 to 9, and holds it.

use logic::{Chip, Logic, Output, number};
use protobench_part::{Bench, Leg, part};

/// All the bars, while it is low.
const LT: Leg = Leg(2);
/// None of them, while it is low.
const BL: Leg = Leg(3);
/// Holds the number while it is high.
const LE: Leg = Leg(4);
const INPUTS: [usize; 4] = [6, 0, 1, 5];

/// The bars of each number, `a` in bit 0. Its 6 and its 9 have no tail, and
/// what is above 9 is dark.
const BARS: [u8; 10] = [
    0b011_1111, 0b000_0110, 0b101_1011, 0b100_1111, 0b110_0110, 0b110_1101, 0b111_1100, 0b000_0111,
    0b111_1111, 0b110_0111,
];

/// The chip.
#[derive(Debug)]
pub struct Digit(u8);

impl Chip for Digit {
    const VCC: Leg = Leg(15);
    const GND: Leg = Leg(7);
    const OUTPUTS: &'static [Leg] = &[Leg(12), Leg(11), Leg(10), Leg(9), Leg(8), Leg(14), Leg(13)];

    fn fresh(_: &Bench) -> Self {
        Self(0)
    }

    fn heard(&mut self, bench: &Bench) {
        if !bench.is_high(LE) {
            self.0 = number(bench, &INPUTS);
        }
    }

    fn says(&self, bench: &Bench) -> u32 {
        let bars = BARS.get(usize::from(self.0)).copied().unwrap_or(0);
        match (bench.is_high(LT), bench.is_high(BL)) {
            (false, _) => 0x7f,
            (true, false) => 0,
            (true, true) => bars.into(),
        }
    }

    fn output(_: f64) -> Output {
        // Up by a transistor, 1.2 V less at 20 mA; down by little.
        Output {
            less: 0.6,
            up: 30.0,
            down: 400.0,
        }
    }
}

part!(Logic<Digit>);
