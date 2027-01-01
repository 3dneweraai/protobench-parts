//! The 74HC02: four gates of two inputs, each high only when both are low.

use logic::{Chip, Logic, gates};
use protobench_part::{Bench, Leg, part};

/// The two inputs of each gate.
const INPUTS: [[usize; 2]; 4] = [[1, 2], [4, 5], [7, 8], [10, 11]];

/// The chip. It holds nothing.
#[derive(Debug)]
pub struct Gates;

impl Chip for Gates {
    const VCC: Leg = Leg(13);
    const GND: Leg = Leg(6);
    const OUTPUTS: &'static [Leg] = &[Leg(0), Leg(3), Leg(9), Leg(12)];

    fn fresh(_: &Bench) -> Self {
        Self
    }

    fn says(&self, bench: &Bench) -> u32 {
        gates(bench, &INPUTS, |[a, b]| !(a || b))
    }
}

part!(Logic<Gates>);
