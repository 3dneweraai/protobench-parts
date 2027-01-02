//! A sound sensor: a microphone and an LM393, which holds the output low at
//! the crests of a sound that is loud enough.

use protobench_part::{Bench, Leg, Part, Span, Time, part};

const GND: Leg = Leg(1);
const OUT: Leg = Leg(2);

/// What its output resists while it is low, in ohms.
const LOW: f64 = 50.0;
/// A wave of 1 kHz, for that is how often a clap mostly goes up and down. In
/// microseconds, as what follows.
const WAVE: u64 = 1_000;
/// How long over the trimmer a wave is that just gets there, and how much
/// longer for each decibel more, up to half of it: the other half goes down.
const LEAST: u64 = 60;
const MORE: f64 = 22.0;
const MOST: f64 = 440.0;

/// The sensor.
#[derive(Debug, Default)]
pub struct Sound {
    is_fed: bool,
    /// Whether it is at a crest.
    is_low: bool,
    /// When the wave it is in goes on to what comes next.
    next: Option<Time>,
}

impl Sound {
    /// How long its output is low in each wave, if it hears it, in
    /// microseconds.
    fn crest(bench: &Bench) -> Option<u64> {
        let over = bench.setting(0) - bench.setting(1);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let longer = (over * MORE).clamp(0.0, MOST) as u64;
        (over >= 0.0).then(|| LEAST + longer)
    }

    fn quiet(&mut self, bench: &mut Bench) {
        (self.is_low, self.next) = (false, None);
        bench.let_go(OUT);
        bench.sleep();
    }
}

impl Part for Sound {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn set(&mut self, bench: &mut Bench) {
        // A hand does not say when it is: what comes next is told at once.
        if self.is_fed && self.next.is_none() && Self::crest(bench).is_some() {
            bench.wake_at(Time::from_ps(0));
        }
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.is_fed = is_fed;
        self.quiet(bench);
        if is_fed && Self::crest(bench).is_some() {
            bench.wake_at(at);
        }
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        let Some(crest) = Self::crest(bench).filter(|_| self.is_fed) else {
            self.quiet(bench);
            return;
        };
        self.is_low = !self.is_low;
        let next = if self.is_low {
            bench.pull(OUT, GND, LOW);
            at + Span::from_us(crest)
        } else {
            bench.let_go(OUT);
            at + Span::from_us(WAVE - crest)
        };
        self.next = Some(next);
        bench.wake_at(next);
    }
}

part!(Sound);
