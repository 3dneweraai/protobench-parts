//! The 74HC165: while `PL` is low it takes its eight inputs, and then hands them
//! over on `Q7`, one more each time `CP` goes up, the last first.

use logic::{Chip, number};
use protobench_part::{Bench, Leg, part};

/// Takes the inputs while it is low.
const PL: Leg = Leg(0);
/// The clock, and what holds it still while high. Either goes up with the other
/// low, and it ticks.
const CP: Leg = Leg(1);
const CE: Leg = Leg(14);
/// What goes in behind, for the next chip in a chain.
const DS: Leg = Leg(9);
/// The inputs, `D0` to `D7`.
const INPUTS: [usize; 8] = [10, 11, 12, 13, 2, 3, 4, 5];

/// The chip.
#[derive(Debug)]
pub struct Inputs {
    stages: u8,
    clock: bool,
}

impl Inputs {
    fn clock(bench: &Bench) -> bool {
        bench.is_high(CP) || bench.is_high(CE)
    }
}

impl Chip for Inputs {
    const VCC: Leg = Leg(15);
    const GND: Leg = Leg(7);
    const OUTPUTS: &'static [Leg] = &[Leg(8), Leg(6)];

    fn fresh(bench: &Bench) -> Self {
        Self {
            stages: 0,
            clock: Self::clock(bench),
        }
    }

    fn heard(&mut self, bench: &Bench) {
        let clock = Self::clock(bench);
        let was = std::mem::replace(&mut self.clock, clock);
        let rose = clock && !was;
        if !bench.is_high(PL) {
            self.stages = number(bench, &INPUTS);
        } else if rose {
            self.stages = self.stages << 1 | u8::from(bench.is_high(DS));
        }
    }

    fn says(&self, _: &Bench) -> u32 {
        if self.stages & 0x80 == 0 { 0b10 } else { 0b01 }
    }
}

part!(logic::Logic<Inputs>);
