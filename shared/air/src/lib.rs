//! The sensors of temperature and humidity that talk on one wire: the DHT11
//! and the DHT22.
//!
//! The wire is pulled up by a resistor. Whoever asks holds it low for a
//! while and lets it go; the sensor then holds it low and lets it go 41
//! times, and how long it leaves it high each time is a bit.

use protobench_part::{Asked, Bench, Leg, Span, Time};

const DATA: Leg = Leg(1);
const GND: Leg = Leg(3);

/// What it pulls the wire down by, in ohms.
const PULLS: f64 = 100.0;
/// After power comes it is not to be asked for a second: it does not answer.
const WAKES: Span = Span::from_ms(1_000);
/// From the wire let go to its answer.
const ANSWERS: Span = Span::from_us(30);
/// It holds the wire low, then leaves it high, this long, before the bits.
const READY: Span = Span::from_us(80);
/// The wire is low this long before each bit, and after the last.
const BEFORE: Span = Span::from_us(50);
/// Then high for this long, for a zero and for a one.
const ZERO: Span = Span::from_us(27);
const ONE: Span = Span::from_us(70);
/// Times it holds the wire in an answer: once for itself, once before each
/// bit, and once after the last.
const HOLDS: u32 = 42;

/// What one of the two is.
pub trait Sort {
    /// How long the wire has to be held low for it to answer: the least the
    /// datasheet gives.
    const ASKED: Span;
    /// How often it measures. Asked sooner, it says the same again.
    const EVERY: Span;

    /// The four bytes it tells the air in, so many degrees Celsius warm and so
    /// many percent damp. What is past what it measures is told as the end of
    /// it.
    fn tells(celsius: f64, percent: f64) -> [u8; 4];
}

/// A sensor of a sort.
#[derive(Debug, Default)]
pub struct Air {
    /// Since when it is fed.
    fed: Time,
    /// Since when somebody else holds the wire low.
    fell: Option<Time>,
    /// When it last measured, and what it then answers.
    measured: Option<(Time, [u8; 5])>,
    /// How many times it held the wire and let it go, both counted, in the
    /// answer that is going on.
    moves: Option<u32>,
    asked: Asked,
}

impl Air {
    /// Power came or went.
    pub fn fed(&mut self, bench: &mut Bench, at: Time) {
        // With nothing to feed it, it forgets all and holds nothing.
        let asked = std::mem::take(&mut self.asked);
        *self = Self {
            fed: at,
            asked,
            fell: (!bench.is_high(DATA)).then_some(at),
            ..Self::default()
        };
        bench.sleep();
        bench.let_go(DATA);
    }

    /// The wire went up or down.
    pub fn heard<S: Sort>(&mut self, bench: &mut Bench, at: Time) {
        if self.moves.is_some() {
            // While it talks it does not listen.
            return;
        }
        if !bench.is_high(DATA) {
            self.fell.get_or_insert(at);
            return;
        }
        let Some(fell) = self.fell.take() else {
            return;
        };
        let held = at - fell;
        if held < S::ASKED {
            // Its own hold, as it ends, is no question at all.
            if held <= Span::from_us(1) {
                return;
            }
            self.asked.too_short += 1;
        } else if at - self.fed < WAKES {
            self.asked.too_soon += 1;
        } else {
            self.asked.answered += 1;
            self.answer::<S>(bench, at);
        }
        bench.show(&self.asked);
    }

    /// Measures, unless it just did, and starts its answer.
    fn answer<S: Sort>(&mut self, bench: &mut Bench, at: Time) {
        let fresh = self.measured.filter(|(when, _)| at - *when < S::EVERY);
        self.measured = fresh.or_else(|| {
            let four = S::tells(bench.setting(0), bench.setting(1));
            let sum = four.iter().fold(0_u8, |sum, byte| sum.wrapping_add(*byte));
            Some((at, [four[0], four[1], four[2], four[3], sum]))
        });
        self.moves = Some(0);
        bench.wake_at(at + ANSWERS);
    }

    /// It holds the wire, or lets it go.
    pub fn wake(&mut self, bench: &mut Bench, at: Time) {
        let (Some(moves), Some((_, bytes))) = (self.moves, self.measured) else {
            return;
        };
        self.moves = Some(moves + 1);
        let hold = moves / 2;
        if moves % 2 == 0 {
            bench.pull(DATA, GND, PULLS);
            bench.wake_at(at + if hold == 0 { READY } else { BEFORE });
            return;
        }
        bench.let_go(DATA);
        if hold + 1 == HOLDS {
            // The last time it lets go, the wire is free again: low by its own
            // hold, until it hears it go up; or by somebody else's, who is
            // asking again.
            self.moves = None;
            self.fell = (!bench.is_high(DATA)).then_some(at);
            return;
        }
        let high = match hold.checked_sub(1) {
            None => READY,
            Some(bit) => {
                let byte = bytes[bit as usize / 8];
                if byte >> (7 - bit % 8) & 1 == 1 {
                    ONE
                } else {
                    ZERO
                }
            }
        };
        bench.wake_at(at + high);
    }
}
