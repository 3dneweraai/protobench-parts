//! The 74HC86: four gates of two inputs, each high when the two are not the same.

use logic::{Chip, Logic, gates};
use protobench_part::{Bench, Leg, part};

/// The two inputs of each gate.
const INPUTS: [[usize; 2]; 4] = [[0, 1], [3, 4], [8, 9], [11, 12]];

/// The chip. It holds nothing.
#[derive(Debug)]
pub struct Gates;

impl Chip for Gates {
    const VCC: Leg = Leg(13);
    const GND: Leg = Leg(6);
    const OUTPUTS: &'static [Leg] = &[Leg(2), Leg(5), Leg(7), Leg(10)];

    fn fresh(_: &Bench) -> Self {
        Self
    }

    fn says(&self, bench: &Bench) -> u32 {
        gates(bench, &INPUTS, |[a, b]| a != b)
    }
}

part!(Logic<Gates>);
