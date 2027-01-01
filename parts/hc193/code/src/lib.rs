//! The 74HC193: a counter from 0 to 15, with a clock to go up and another to go
//! down.

use logic::{Chip, number};
use protobench_part::{Bench, Leg, part};

/// Its two clocks. Each counts as it goes up, with the other high.
const DOWN: Leg = Leg(3);
const UP: Leg = Leg(4);
/// Takes the number on `D0` to `D3` while it is low.
const LOAD: Leg = Leg(10);
/// Back to 0 while it is high.
const CLR: Leg = Leg(13);
const INPUTS: [usize; 4] = [14, 0, 9, 8];

/// The chip.
#[derive(Debug)]
pub struct Counter {
    count: u8,
    down: bool,
    up: bool,
}

impl Chip for Counter {
    const VCC: Leg = Leg(15);
    const GND: Leg = Leg(7);
    const OUTPUTS: &'static [Leg] = &[Leg(2), Leg(1), Leg(5), Leg(6), Leg(11), Leg(12)];

    fn fresh(bench: &Bench) -> Self {
        Self {
            count: 0,
            down: bench.is_high(DOWN),
            up: bench.is_high(UP),
        }
    }

    fn heard(&mut self, bench: &Bench) {
        let (down, up) = (bench.is_high(DOWN), bench.is_high(UP));
        let went_up = up && !self.up && down;
        let went_down = down && !self.down && up;
        (self.down, self.up) = (down, up);
        if bench.is_high(CLR) {
            self.count = 0;
        } else if !bench.is_high(LOAD) {
            self.count = number(bench, &INPUTS);
        } else if went_up && !went_down {
            self.count = (self.count + 1) & 0xf;
        } else if went_down && !went_up {
            self.count = self.count.wrapping_sub(1) & 0xf;
        }
    }

    fn says(&self, _: &Bench) -> u32 {
        // Low for as long as the clock that is about to carry is.
        let carries = self.count == 15 && !self.up;
        let borrows = self.count == 0 && !self.down;
        u32::from(self.count) | u32::from(!carries) << 4 | u32::from(!borrows) << 5
    }
}

part!(logic::Logic<Counter>);
