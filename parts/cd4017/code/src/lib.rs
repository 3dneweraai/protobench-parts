//! The CD4017: ten outputs of which one is high, and each rise of its clock
//! passes it on to the next.

use logic::{Chip, Output, cd};
use protobench_part::{Bench, Leg, part};

/// Holds the clock still while it is high. With the clock high, its fall ticks
/// too.
const INH: Leg = Leg(12);
const CLK: Leg = Leg(13);
/// Back to the first while it is high.
const RST: Leg = Leg(14);

/// The chip.
#[derive(Debug)]
pub struct Decade {
    place: u8,
    clock: bool,
}

impl Decade {
    fn clock(bench: &Bench) -> bool {
        bench.is_high(CLK) && !bench.is_high(INH)
    }
}

impl Chip for Decade {
    const VCC: Leg = Leg(15);
    const GND: Leg = Leg(7);
    const OUTPUTS: &'static [Leg] = &[
        Leg(2),
        Leg(1),
        Leg(3),
        Leg(6),
        Leg(9),
        Leg(0),
        Leg(4),
        Leg(5),
        Leg(8),
        Leg(10),
        Leg(11),
    ];

    fn fresh(bench: &Bench) -> Self {
        Self {
            place: 0,
            clock: Self::clock(bench),
        }
    }

    fn heard(&mut self, bench: &Bench) {
        let clock = Self::clock(bench);
        let was = std::mem::replace(&mut self.clock, clock);
        let rose = clock && !was;
        if bench.is_high(RST) {
            self.place = 0;
        } else if rose {
            self.place = (self.place + 1) % 10;
        }
    }

    fn says(&self, _: &Bench) -> u32 {
        1 << self.place | u32::from(self.place < 5) << 10
    }

    fn output(volts: f64) -> Output {
        cd(volts)
    }
}

part!(logic::Logic<Decade>);
