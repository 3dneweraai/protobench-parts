//! The shift register everyone has, a 74HC595. Each time `SHCP` goes up the
//! bit on `DS` goes into the first of eight stages and the others move one
//! along; when `STCP` goes up, what the stages hold comes out on `Q0` to
//! `Q7`. The last stage is also on `Q7S`, to go into the next chip.

use protobench_part::{Bench, Leg, Part, Time, part};

/// The outputs, `Q0` to `Q7`: pin 15, then pins 1 to 7.
const Q: [Leg; 8] = [
    Leg(14),
    Leg(0),
    Leg(1),
    Leg(2),
    Leg(3),
    Leg(4),
    Leg(5),
    Leg(6),
];
const GND: Leg = Leg(7);
/// The last stage, for the next chip in the chain: pin 9.
const Q7S: Leg = Leg(8);
/// Empties the stages while it is low: pin 10.
const MR: Leg = Leg(9);
/// The clock that shifts, pin 11.
const SHCP: Leg = Leg(10);
/// The clock that shows what was shifted, pin 12.
const STCP: Leg = Leg(11);
/// Lets go of the outputs while it is high: pin 13.
const OE: Leg = Leg(12);
/// The bit that goes in, pin 14.
const DS: Leg = Leg(13);
const VCC: Leg = Leg(15);

/// Of an output, in ohms: it loses about 0.2 V giving or taking 6 mA.
const OUTPUT: f64 = 30.0;

/// The chip.
#[derive(Debug, Default)]
pub struct ShiftRegister {
    /// The eight stages, the newest bit in bit 0, and what the outputs hold.
    stages: u8,
    held: u8,
    /// The stages before the clock last ticked, and when that was: a latch
    /// at the same instant takes those.
    before: (Time, u8),
    /// The two clocks as it last saw them.
    clock: bool,
    latch: bool,
}

impl ShiftRegister {
    /// What `Q0` to `Q7` and `Q7S` show.
    fn show(&self, bench: &mut Bench) {
        let to = |is_high: bool| if is_high { VCC } else { GND };
        let lets_go = bench.is_high(OE);
        for (n, leg) in Q.into_iter().enumerate() {
            if lets_go {
                bench.let_go(leg);
            } else {
                bench.pull(leg, to(self.held >> n & 1 == 1), OUTPUT);
            }
        }
        bench.pull(Q7S, to(self.stages & 0x80 != 0), OUTPUT);
    }
}

impl Part for ShiftRegister {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, _: bool) {
        // Without power it forgets, and a clock that is high as power comes
        // did not tick.
        (self.stages, self.held) = (0, 0);
        (self.clock, self.latch) = (bench.is_high(SHCP), bench.is_high(STCP));
        self.show(bench);
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        let (clock, latch) = (bench.is_high(SHCP), bench.is_high(STCP));
        if !bench.is_high(MR) {
            self.stages = 0;
        } else if clock && !self.clock {
            self.before = (at, self.stages);
            self.stages = self.stages << 1 | u8::from(bench.is_high(DS));
        }
        if latch && !self.latch {
            // Both clocks at once: what is shown is one tick behind.
            let (ticked, before) = self.before;
            self.held = if ticked == at { before } else { self.stages };
        }
        (self.clock, self.latch) = (clock, latch);
        self.show(bench);
    }
}

part!(ShiftRegister);
