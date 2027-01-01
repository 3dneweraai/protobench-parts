//! The 74HC14: six inverters that do not waver. One goes low once
//! its input is above half of the supply, and is not back until the input is
//! under a third of it.

use logic::{Chip, gates};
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

part!(logic::Logic<Inverters>);
