//! A rotary encoder with detents, an EC11 as the KY-040 module carries: a
//! knob that turns forever and clicks into place 20 times a turn.
//!
//! Inside, two contacts, A and B, close to a common leg one after the other.
//! Between two clicks each closes and opens once, a quarter of the way apart:
//! turned clockwise A goes first, and the other way B does. That is all a
//! program has to tell which way it went. At rest in a click both are open.

use protobench_part::{Bench, CLOSED, Knob, OPEN, Part, Span, part};

/// Clicks in a whole turn.
const CLICKS: i32 = 20;
/// How long a brisk hand takes for a quarter of a click: 16 ms a click, half a
/// turn in 160 ms.
const QUARTER: Span = Span::from_ms(4);
/// The contacts A and B, by their places among its branches.
const CONTACTS: [usize; 2] = [2, 3];

/// The encoder.
#[derive(Debug)]
pub struct Encoder {
    knob: Knob,
}

/// The click a hand takes it to. Whole ones, and far fewer than would not fit.
#[allow(clippy::cast_possible_truncation)]
fn click(bench: &Bench) -> i64 {
    bench.setting(0) as i64
}

impl Encoder {
    /// Whether a hand is still turning it.
    fn is_turning(&self) -> bool {
        self.knob.quarters != self.knob.told * 4
    }

    /// Time passes. Says whether a contact changed.
    fn turn(&mut self, span: Span) -> bool {
        self.knob.waited += span.as_ps();
        let mut moved = false;
        while self.knob.waited >= QUARTER.as_ps() && self.is_turning() {
            self.knob.waited -= QUARTER.as_ps();
            self.knob.quarters += (self.knob.told * 4 - self.knob.quarters).signum();
            moved = true;
        }
        if !self.is_turning() {
            // What is left over is not for the next turn.
            self.knob.waited = 0;
        }
        moved
    }

    /// Whether A and B are closed to the common leg now.
    fn contacts(&self) -> [bool; 2] {
        match self.knob.quarters.rem_euclid(4) {
            0 => [false, false],
            1 => [true, false],
            2 => [true, true],
            _ => [false, true],
        }
    }

    fn show(&self, bench: &mut Bench) {
        #[allow(clippy::cast_precision_loss)]
        let quarters = self.knob.quarters as f64;
        bench.turns_to(quarters * 360.0 / f64::from(CLICKS * 4));
        bench.show(&self.knob);
    }
}

impl Part for Encoder {
    fn new(bench: &mut Bench) -> Self {
        // At rest in a click.
        let told = click(bench);
        let knob = Knob {
            quarters: told * 4,
            told,
            waited: 0,
        };
        let encoder = Self { knob };
        encoder.show(bench);
        encoder
    }

    fn set(&mut self, bench: &mut Bench) {
        // A hand starts taking it there, from wherever it is.
        self.knob.told = click(bench);
        self.show(bench);
    }

    fn pass(&mut self, bench: &mut Bench, span: Span, _: f64) {
        if !self.is_turning() {
            if self.knob.waited > 0 {
                self.knob.waited = 0;
                self.show(bench);
            }
            return;
        }
        if self.turn(span) {
            for (branch, is_closed) in CONTACTS.into_iter().zip(self.contacts()) {
                bench.resists(branch, if is_closed { CLOSED } else { OPEN });
            }
        }
        self.show(bench);
    }
}

part!(Encoder);
