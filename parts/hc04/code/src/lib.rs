//! The 74HC04: six inverters, each high when its input is low.

use logic::{Chip, Logic, gates};
use protobench_part::{Bench, Leg, part};

/// The input of each.
const INPUTS: [[usize; 1]; 6] = [[0], [2], [4], [8], [10], [12]];

/// The chip. It holds nothing.
#[derive(Debug)]
pub struct Inverters;

impl Chip for Inverters {
    const VCC: Leg = Leg(13);
    const GND: Leg = Leg(6);
    const OUTPUTS: &'static [Leg] = &[Leg(1), Leg(3), Leg(5), Leg(7), Leg(9), Leg(11)];

    fn fresh(_: &Bench) -> Self {
        Self
    }

    fn says(&self, bench: &Bench) -> u32 {
        gates(bench, &INPUTS, |[a]| !a)
    }
}

part!(Logic<Inverters>);
