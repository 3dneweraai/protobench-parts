//! The HX711 on its board: it feeds a load cell, measures the few millivolts
//! that come back, ten times a second, and says each measure in 24 bits.
//!
//! `DT` goes low when there is a new one. Each pulse on `SCK` then takes a bit
//! of it, the highest first, and the pulses after the last say what to measure
//! next: one for `A` at a gain of 128, two for `B` at 32, three for `A` at 64.
//! With `SCK` left high it goes to sleep, and the cell with it.

use protobench_part::{Bench, Leg, Part, Span, Time, part};

const GND: Leg = Leg(0);
const DT: Leg = Leg(1);
const SCK: Leg = Leg(2);
const VCC: Leg = Leg(3);
/// What the cell is fed by.
const FEEDS: Leg = Leg(4);
/// The two inputs, each by its two legs.
const A: [Leg; 2] = [Leg(7), Leg(6)];
const B: [Leg; 2] = [Leg(9), Leg(8)];

/// Of its output, in ohms, and of what feeds the cell.
const OUTPUT: f64 = 100.0;
const FEED: f64 = 1.0;
/// The board feeds the cell by this many volts, and by a little less than what
/// it is fed when that is not enough.
const FED: f64 = 4.3;
const DROP: f64 = 0.1;

/// It measures this often, by how its board is made.
const EVERY: Span = Span::from_ms(100);
/// The first measure after power, after sleep, or of something else.
const SETTLES: Span = Span::from_ms(400);
/// `SCK` high for longer than this puts it to sleep.
const SLEEPS: Span = Span::from_us(60);
/// The bits of a measure, and half of all it can say.
const BITS: u8 = 24;
const HALF: f64 = 8_388_608.0;

/// What it measures, by how many pulses there were after the bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Input {
    #[default]
    A128,
    B32,
    A64,
}

/// The chip.
#[derive(Debug, Default)]
pub struct Hx711 {
    input: Input,
    is_fed: bool,
    is_asleep: bool,
    clock: bool,
    /// When `SCK` last went up.
    rose: Time,
    /// When it measures next.
    next: Time,
    /// The last measure that nobody began to read, and the one being read.
    fresh: Option<u32>,
    reads: u32,
    /// How many pulses there were since it began to be read.
    pulses: u8,
}

impl Hx711 {
    fn says(bench: &mut Bench, high: bool) {
        bench.pull(DT, if high { VCC } else { GND }, OUTPUT);
    }

    /// As power leaves it, and a sleep too.
    fn starts(&mut self, bench: &mut Bench, at: Time) {
        (self.input, self.is_asleep) = (Input::A128, false);
        (self.fresh, self.pulses) = (None, 0);
        self.next = at + SETTLES;
        Self::says(bench, true);
        Self::feeds(bench);
    }

    fn feeds(bench: &mut Bench) {
        let fed = bench.volts(VCC) - bench.volts(GND);
        let volts = FED.min(fed - DROP).max(0.0);
        bench.pull_above(FEEDS, GND, volts, FEED);
    }

    /// Asks for what comes first: the next measure, or sleep.
    fn waits(&self, bench: &mut Bench) {
        let sleeps = self.rose + SLEEPS;
        match (self.is_asleep, self.clock) {
            (true, _) => bench.sleep(),
            (false, true) => bench.wake_at(sleeps.min(self.next)),
            (false, false) => bench.wake_at(self.next),
        }
    }

    /// What there is between the two legs of an input, as the number it says.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn measures(&self, bench: &Bench) -> u32 {
        let (legs, gain) = match self.input {
            Input::A128 => (A, 128.0),
            Input::B32 => (B, 32.0),
            Input::A64 => (A, 64.0),
        };
        let across = bench.volts(legs[0]) - bench.volts(legs[1]);
        let most = 0.5 * (bench.volts(FEEDS) - bench.volts(GND)) / gain;
        if most <= 0.0 {
            return 0;
        }
        let all = (across / most * HALF).round().clamp(-HALF, HALF - 1.0);
        (all as i32).cast_unsigned() & 0xff_ffff
    }
}

impl Part for Hx711 {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.is_fed = is_fed;
        (self.clock, self.rose) = (bench.is_high(SCK), at);
        if is_fed {
            self.starts(bench, at);
            self.waits(bench);
        } else {
            bench.sleep();
        }
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        let clock = bench.is_high(SCK);
        if clock == self.clock {
            return;
        }
        self.clock = clock;
        if !clock {
            if self.is_asleep {
                self.starts(bench, at);
            }
            self.waits(bench);
            return;
        }
        self.rose = at;
        if self.pulses == 0
            && let Some(fresh) = self.fresh.take()
        {
            self.reads = fresh;
            self.pulses = 1;
        } else if self.pulses > 0 {
            self.pulses += 1;
        }
        match self.pulses {
            0 => {}
            bit @ 1..=BITS => Self::says(bench, self.reads >> (BITS - bit) & 1 == 1),
            more => {
                Self::says(bench, true);
                let input = match more - BITS {
                    1 => Input::A128,
                    2 => Input::B32,
                    _ => Input::A64,
                };
                if input != self.input {
                    self.input = input;
                    self.next = at + SETTLES;
                }
                // No more than three are counted.
                self.pulses = more.min(BITS + 3);
            }
        }
        self.waits(bench);
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        if !self.is_fed {
            return;
        }
        if self.clock && at - self.rose >= SLEEPS {
            self.is_asleep = true;
            Self::says(bench, true);
            bench.let_go(FEEDS);
        } else if at >= self.next {
            self.next = at + EVERY;
            // In the middle of a reading, what is being read stays.
            if !(1..=BITS).contains(&self.pulses) {
                self.pulses = 0;
                self.fresh = Some(self.measures(bench));
                Self::says(bench, false);
            }
            Self::feeds(bench);
        }
        self.waits(bench);
    }
}

part!(Hx711);
