//! An SHT31 on its small purple board, the GY-SHT31-D: how warm the air is,
//! and how damp, as exactly as a hobby asks.
//!
//! It is told what to do with two bytes, and measures once or over and over by
//! itself. It measures without an error: a real one is up to 0.2 °C and 2 %
//! out. Its heater is heard, and heats nothing.

use checked::crc;
use protobench_part::{Asked, Bench, Part, Span, Time, part};

/// What it is told.
const FETCH: u16 = 0xe000;
const FASTER: u16 = 0x2b32;
const STOP: u16 = 0x3093;
const AGAIN: u16 = 0x30a2;
const HEAT: u16 = 0x306d;
const COOL: u16 = 0x3066;
const STATUS: u16 = 0xf32d;
const CLEAR: u16 = 0x3041;
/// In what it says of itself: that something happened, that it heats, that it
/// began again, and that it did not know what it was told.
const HAPPENED: u16 = 1 << 15;
const HEATS: u16 = 1 << 13;
const BEGAN: u16 = 1 << 4;
const UNKNOWN: u16 = 1 << 1;
/// What a wire that nobody pulls low reads as.
const NOTHING: u8 = 0xff;

/// The sensor.
#[derive(Debug, Default)]
pub struct Sht31 {
    /// The first of the two bytes of what it is told.
    first: Option<u8>,
    status: u16,
    /// How long it goes from one measure to the next by itself, if it does.
    every: Option<Span>,
    /// How long it takes to measure.
    takes: Span,
    /// What it measured and nobody read.
    measured: Option<[u16; 2]>,
    /// What it says next, and how much of it there is, and is said.
    says: [u8; 6],
    long: usize,
    said: usize,
    asked: Asked,
}

/// So much of a whole, in 16 bits.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn bits(share: f64) -> u16 {
    (share * 65_535.0 + 0.5).clamp(0.0, 65_535.0) as u16
}

/// How long it measures, as it usually does, by how finely it was told to:
/// high, medium and low. For those that it is told once, and for those that it
/// goes on with by itself.
fn takes(command: u16) -> Option<(Span, Option<Span>)> {
    const HIGH: Span = Span::from_us(12_500);
    const MEDIUM: Span = Span::from_us(4_500);
    const LOW: Span = Span::from_us(2_500);
    let every = |ms| Some(Span::from_ms(ms));
    Some(match command {
        0x2c06 | 0x2400 => (HIGH, None),
        0x2c0d | 0x240b => (MEDIUM, None),
        0x2c10 | 0x2416 => (LOW, None),
        0x2032 => (HIGH, every(2_000)),
        0x2024 => (MEDIUM, every(2_000)),
        0x202f => (LOW, every(2_000)),
        0x2130 => (HIGH, every(1_000)),
        0x2126 => (MEDIUM, every(1_000)),
        0x212d => (LOW, every(1_000)),
        0x2236 => (HIGH, every(500)),
        0x2220 => (MEDIUM, every(500)),
        0x222b => (LOW, every(500)),
        0x2334 => (HIGH, every(250)),
        0x2322 => (MEDIUM, every(250)),
        0x2329 => (LOW, every(250)),
        0x2737 => (HIGH, every(100)),
        0x2721 => (MEDIUM, every(100)),
        0x272a => (LOW, every(100)),
        FASTER => (HIGH, every(250)),
        _ => return None,
    })
}

impl Sht31 {
    fn restart(&mut self, bench: &mut Bench) {
        self.status = HAPPENED | BEGAN;
        (self.every, self.measured) = (None, None);
        (self.first, self.long) = (None, 0);
        bench.sleep();
    }

    fn told(&mut self, bench: &mut Bench, at: Time, command: u16) {
        self.long = 0;
        self.status &= !UNKNOWN;
        match command {
            FETCH => self.says_measured(),
            STOP => {
                self.every = None;
                bench.sleep();
            }
            AGAIN => self.restart(bench),
            HEAT => self.status |= HEATS,
            COOL => self.status &= !HEATS,
            CLEAR => self.status &= HEATS,
            STATUS => self.says_word(0, self.status),
            0x6100..=0x61ff | 0xe100..=0xe1ff => {
                bench.refuse("the limits of an SHT31, which its AL leg would tell of");
            }
            _ => match takes(command) {
                Some((takes, every)) => {
                    (self.takes, self.every) = (takes, every);
                    self.measured = None;
                    bench.wake_at(at + takes);
                }
                None => self.status |= UNKNOWN,
            },
        }
    }

    /// Two bytes, and the check after them.
    fn says_word(&mut self, from: usize, word: u16) {
        let [high, low] = word.to_be_bytes();
        self.says[from..from + 3].copy_from_slice(&[high, low, crc(0xff, &[high, low])]);
        self.long = from + 3;
    }

    /// What it measured is said once.
    fn says_measured(&mut self) {
        if let Some([warm, damp]) = self.measured.take() {
            self.says_word(0, warm);
            self.says_word(3, damp);
        }
    }
}

impl Part for Sht31 {
    fn new(bench: &mut Bench) -> Self {
        let mut sensor = Self::default();
        sensor.restart(bench);
        sensor
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, _: bool) {
        self.restart(bench);
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        self.first = None;
        if !reads {
            return;
        }
        self.said = 0;
        if self.long == 0 && self.every.is_none() {
            self.says_measured();
        }
        if self.long == 0 {
            self.asked.too_soon = self.asked.too_soon.saturating_add(1);
        } else {
            self.asked.answered = self.asked.answered.saturating_add(1);
        }
        bench.show(&self.asked);
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        match self.first.take() {
            None => self.first = Some(byte),
            Some(first) => self.told(bench, at, u16::from_be_bytes([first, byte])),
        }
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        let byte = self.says[..self.long].get(self.said).copied();
        self.said += 1;
        byte.unwrap_or(NOTHING)
    }

    fn released(&mut self, _: &mut Bench, _: Time) {
        // What was read is gone, and the next to read gets what comes next.
        if self.said > 0 {
            (self.long, self.said) = (0, 0);
        }
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        let (warm, damp) = (bench.setting(0), bench.setting(1));
        self.measured = Some([bits((warm + 45.0) / 175.0), bits(damp / 100.0)]);
        if let Some(every) = self.every {
            bench.wake_at(at + every);
        }
    }
}

part!(Sht31);
