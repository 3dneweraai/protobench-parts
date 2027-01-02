//! The 74HC74: two memories of one bit. As its clock goes up each takes what is
//! on D, and holds it until the next.

use logic::Chip;
use protobench_part::{Bench, Leg, part};

/// The legs of each: what empties it and what fills it, while low, its bit and
/// its clock.
const CLEARS: [Leg; 2] = [Leg(0), Leg(12)];
const PRESETS: [Leg; 2] = [Leg(3), Leg(9)];
const BITS: [Leg; 2] = [Leg(1), Leg(11)];
const CLOCKS: [Leg; 2] = [Leg(2), Leg(10)];

/// The chip.
#[derive(Debug)]
pub struct FlipFlops {
    holds: [bool; 2],
    /// Its clocks, as it last saw them.
    clocks: [bool; 2],
}

impl Chip for FlipFlops {
    const VCC: Leg = Leg(13);
    const GND: Leg = Leg(6);
    const OUTPUTS: &'static [Leg] = &[Leg(4), Leg(5), Leg(8), Leg(7)];

    fn fresh(bench: &Bench) -> Self {
        // A clock that is high as power comes did not go up.
        Self {
            holds: [false; 2],
            clocks: CLOCKS.map(|leg| bench.is_high(leg)),
        }
    }

    fn heard(&mut self, bench: &Bench) {
        for n in [0, 1] {
            let clock = bench.is_high(CLOCKS[n]);
            let was = std::mem::replace(&mut self.clocks[n], clock);
            let rose = clock && !was;
            if !bench.is_high(CLEARS[n]) {
                self.holds[n] = false;
            } else if !bench.is_high(PRESETS[n]) {
                self.holds[n] = true;
            } else if rose {
                self.holds[n] = bench.is_high(BITS[n]);
            }
        }
    }

    fn says(&self, bench: &Bench) -> u32 {
        let each = [0, 1].map(|n| {
            // With both low, both of its outputs are high.
            let [clears, fills] = [CLEARS[n], PRESETS[n]].map(|leg| !bench.is_high(leg));
            let is = self.holds[n] || fills;
            u32::from(is) | u32::from(!is || clears) << 1
        });
        each[0] | each[1] << 2
    }
}

part!(logic::Logic<FlipFlops>);
