//! An HTU21D on its small board, the GY-21: how warm the air is, and how damp.
//!
//! It is told with one byte to measure one of the two. While it does, it does
//! not answer at its own address; or, by another byte, it holds the clock until
//! it is done, and that one is answered here at once, with no wait. It measures
//! without an error: a real one is up to 0.4 °C and 3 % out. Its heater is
//! heard, and heats nothing.

use checked::crc;
use protobench_part::{Asked, Bench, Part, Span, Time, part};

/// What it is told: to measure and hold the clock, or not to hold it, to have
/// its one register written or read, to begin again, and the first of two bytes
/// that ask who it is.
const WARM_HELD: u8 = 0xe3;
const DAMP_HELD: u8 = 0xe5;
const WARM: u8 = 0xf3;
const DAMP: u8 = 0xf5;
const WRITE: u8 = 0xe6;
const READ: u8 = 0xe7;
const AGAIN: u8 = 0xfe;
const WHO_FIRST: u8 = 0xfa;
const WHO_LAST: u8 = 0xfc;

/// Its register as it wakes, and the bits of it that are written: how finely it
/// measures, its heater, and what it does with its own numbers.
const USUAL: u8 = 0x02;
const WRITTEN: u8 = 0x87;
/// How long it takes to begin again.
const WAKES: Span = Span::from_ms(15);
/// Who it is: every one begins with HT, and ends with 0x32 and something.
const WHO: [u8; 8] = [0x48, 0x54, 0x00, 0x1c, 0x5a, 0x93, 0x32, 0x6e];
/// What a wire that nobody pulls low reads as.
const NOTHING: u8 = 0xff;

/// The sensor.
#[derive(Debug)]
pub struct Htu21d {
    register: u8,
    /// What it was told that wants another byte after it.
    told: Option<u8>,
    /// Since when it answers.
    free: Time,
    /// What it says next, how much of it there is, and is said.
    says: [u8; 8],
    long: usize,
    said: usize,
    asked: Asked,
}

impl Htu21d {
    fn fresh(at: Time, asked: Asked) -> Self {
        Self {
            register: USUAL,
            told: None,
            free: at,
            says: [0; 8],
            long: 0,
            said: 0,
            asked,
        }
    }

    /// How many bits it measures the warmth and the damp in, and how many
    /// microseconds each usually takes.
    fn finely(&self) -> [(u32, u64); 2] {
        match (self.register & 0x80 != 0, self.register & 1 != 0) {
            (false, false) => [(14, 44_000), (12, 14_000)],
            (false, true) => [(12, 11_000), (8, 2_000)],
            (true, false) => [(13, 22_000), (10, 4_000)],
            (true, true) => [(11, 6_000), (11, 7_000)],
        }
    }

    fn says(&mut self, bytes: &[u8]) {
        self.says[..bytes.len()].copy_from_slice(bytes);
        self.long = bytes.len();
    }

    /// Measures one of the two, and answers how long that takes.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn measure(&mut self, bench: &Bench, is_damp: bool) -> Span {
        let [warm, damp] = self.finely();
        let (share, (bits, us)) = if is_damp {
            ((bench.setting(1) + 6.0) / 125.0, damp)
        } else {
            ((bench.setting(0) + 46.85) / 175.72, warm)
        };
        let read = (share * 65_536.0 + 0.5).clamp(0.0, 65_535.0) as u16;
        // The bits it does not measure are 0, and of the last two the higher
        // one says which of the two this is.
        let read = read & 0xffff << (16 - bits) | u16::from(is_damp) << 1;
        let [high, low] = read.to_be_bytes();
        self.says(&[high, low, crc(0, &[high, low])]);
        Span::from_us(us)
    }

    /// Who it is, in two parts, with a check after each byte or each two.
    fn who(&mut self, first: u8, second: u8) {
        let [a, b, c, d, e, f, g, h] = WHO;
        match (first, second) {
            (WHO_FIRST, 0x0f) => {
                let mut says = [0; 8];
                for (two, byte) in says.as_chunks_mut().0.iter_mut().zip([c, d, e, f]) {
                    *two = [byte, crc(0, &[byte])];
                }
                self.says(&says);
            }
            (WHO_LAST, 0xc9) => {
                self.says(&[g, h, crc(0, &[g, h]), a, b, crc(0, &[a, b])]);
            }
            _ => {}
        }
    }
}

impl Part for Htu21d {
    fn new(_: &mut Bench) -> Self {
        Self::fresh(Time::default(), Asked::default())
    }

    fn fed(&mut self, _: &mut Bench, at: Time, _: bool) {
        *self = Self::fresh(at + WAKES, std::mem::take(&mut self.asked));
    }

    fn answers(&mut self, bench: &mut Bench, at: Time, reads: bool) -> bool {
        let is_free = at >= self.free;
        if reads && !is_free {
            self.asked.too_soon = self.asked.too_soon.saturating_add(1);
            bench.show(&self.asked);
        }
        is_free
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        self.told = None;
        if reads {
            self.said = 0;
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        } else {
            self.long = 0;
        }
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        match (self.told.take(), byte) {
            (Some(WRITE), _) => {
                self.register = self.register & !WRITTEN | byte & WRITTEN;
            }
            (Some(first), _) => self.who(first, byte),
            (None, WARM | DAMP) => self.free = at + self.measure(bench, byte == DAMP),
            (None, WARM_HELD | DAMP_HELD) => {
                self.measure(bench, byte == DAMP_HELD);
            }
            (None, READ) => self.says(&[self.register]),
            (None, AGAIN) => {
                *self = Self::fresh(at + WAKES, std::mem::take(&mut self.asked));
            }
            (None, WRITE | WHO_FIRST | WHO_LAST) => self.told = Some(byte),
            // What it does not know it does not take.
            _ => return false,
        }
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        let byte = self.says[..self.long].get(self.said).copied();
        self.said += 1;
        byte.unwrap_or(NOTHING)
    }
}

part!(Htu21d, answers);
