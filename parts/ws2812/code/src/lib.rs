//! A strip of WS2812 lights, the ones sold as `NeoPixel`: each has a chip
//! of its own, which takes 24 bits off one wire and passes the rest along.
//!
//! A bit is the wire high and then low, 1.25 µs in all: high for 0.4 µs is a
//! 0, high for 0.8 µs is a 1. The wire low for 50 µs shows what was sent, and
//! what comes next is for the first light again. That rest, and the voltages
//! at which the wire is high and low, are told in `part.json`.

use protobench_part::{Bench, Lights, Part, Span, Time, part};

/// Lights on the strip.
const COUNT: usize = 8;
/// What each light takes with nothing lit, in amperes: its chip.
const ASLEEP: f64 = 1e-3;
/// What each color of a light takes at its brightest, in amperes.
const EACH: f64 = 20e-3;
/// What feeds them, in volts.
const SUPPLY: f64 = 5.0;
/// Not for a hair of a change, in amperes: each one solves the circuit.
const HAIR: f64 = 20e-6;
/// How long the wire is high for a 0, and for a 1, in picoseconds.
const ZERO: u64 = 400_000;
const ONE: u64 = 800_000;
/// How far from those a pulse may be, by the datasheet.
const SLACK: u64 = 150_000;

/// The strip.
#[derive(Debug)]
pub struct Strip {
    lights: Lights,
    /// The bits of the light being sent, and how many there are of them.
    word: u32,
    bits: usize,
    /// The lights that have their 24 bits since it last showed, and what
    /// each will show: the ones past them keep what they had.
    sent: usize,
    next: [[u8; 3]; COUNT],
    /// What it took when last looked at, in amperes.
    took: f64,
}

/// What the strip takes from its supply as it is lit, in amperes.
fn amperes(colors: &[[u8; 3]; COUNT]) -> f64 {
    let lit: u32 = colors.as_flattened().iter().map(|c| u32::from(*c)).sum();
    #[allow(clippy::cast_precision_loss)]
    let chips = COUNT as f64 * ASLEEP;
    chips + f64::from(lit) / 255.0 * EACH
}

impl Strip {
    /// The wire came down after being high this long: a bit.
    fn take(&mut self, high: u64) {
        let within = |bit: u64| high >= bit - SLACK && high <= bit + SLACK;
        if !within(ZERO) && !within(ONE) {
            self.lights.strays += 1;
            self.lights.stray = u32::try_from(high / 1_000).unwrap_or(u32::MAX);
        }
        // The chip itself only tells a short pulse from a long one.
        self.word = self.word << 1 | u32::from(high > ZERO.midpoint(ONE));
        self.bits += 1;
        if self.bits < 24 {
            return;
        }
        // Green comes first, then red, then blue. The ninth color on goes
        // out of the other end, to a strip that is not there.
        let [_, green, red, blue] = self.word.to_be_bytes();
        if let Some(light) = self.next.get_mut(self.sent) {
            *light = [red, green, blue];
        }
        (self.word, self.bits) = (0, 0);
        self.sent += 1;
    }
}

impl Part for Strip {
    fn new(_: &mut Bench) -> Self {
        Self {
            lights: Lights::default(),
            word: 0,
            bits: 0,
            sent: 0,
            next: [[0; 3]; COUNT],
            // Dark, each of its chips still takes its own.
            took: amperes(&[[0; 3]; COUNT]),
        }
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, _: bool) {
        // With nothing to feed them the lights go out and forget.
        let took = self.took;
        *self = Self {
            took,
            ..Self::new(bench)
        };
        bench.show(&self.lights);
    }

    fn burst(&mut self, bench: &mut Bench, _: Time, pulses: &[u64], rests: bool) {
        let strays = self.lights.strays;
        for high in pulses {
            self.take(*high);
        }
        let shows = rests && self.sent > 0;
        if rests {
            // The lights that got their 24 bits show them, and bits that were
            // short of a light are forgotten.
            (self.word, self.bits, self.sent) = (0, 0, 0);
        }
        if shows {
            self.lights.colors = self.next;
            self.lights.shows += 1;
        }
        if shows || self.lights.strays != strays {
            bench.show(&self.lights);
        }
    }

    fn pass(&mut self, bench: &mut Bench, _: Span, _: f64) {
        let takes = amperes(&self.lights.colors);
        if (takes - self.took).abs() >= HAIR {
            self.took = takes;
            bench.resists(0, SUPPLY / takes);
        }
    }
}

part!(Strip);
