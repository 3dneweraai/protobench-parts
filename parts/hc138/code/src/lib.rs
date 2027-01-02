//! The 74HC138: of its eight outputs, the one its number says is low and the
//! others high.

use logic::{Chip, number};
use protobench_part::{Bench, Leg, part};

/// The chip. It holds nothing.
#[derive(Debug)]
pub struct Decoder;

impl Chip for Decoder {
    const VCC: Leg = Leg(15);
    const GND: Leg = Leg(7);
    const OUTPUTS: &'static [Leg] = &[
        Leg(14),
        Leg(13),
        Leg(12),
        Leg(11),
        Leg(10),
        Leg(9),
        Leg(8),
        Leg(6),
    ];

    fn fresh(_: &Bench) -> Self {
        Self
    }

    fn says(&self, bench: &Bench) -> u32 {
        // On with the first two low and the third high.
        if number(bench, &[3, 4, 5]) == 0b100 {
            0xff & !(1 << number(bench, &[0, 1, 2]))
        } else {
            0xff
        }
    }
}

part!(logic::Logic<Decoder>);
