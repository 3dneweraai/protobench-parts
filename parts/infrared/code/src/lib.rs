//! A remote control and the eye that sees it: the little black receiver of
//! every kit, a VS1838B, and the flat remote with 21 buttons it comes with.
//!
//! The remote speaks NEC, as most do: a flash of 9 ms and a rest, then 32 bits
//! told by how long the dark after each short flash is, and, for as long as the
//! button is held, a shorter word every 108 ms that only says "still". The
//! flashes blink 38,000 times a second, and the receiver shows none of that:
//! its output is high in the dark and low during each flash.
//!
//! What it sees is what the remote sends, to the microsecond. A real one makes
//! each flash some tens of microseconds longer and each dark as much shorter,
//! by how far the remote is, and sees the sun and some lamps too.

use protobench_part::{Bench, Leg, Part, Span, Time, part};

const OUT: Leg = Leg(0);
const GND: Leg = Leg(1);
const VCC: Leg = Leg(2);

/// The address the remote of the kits sends with each button.
const ADDRESS: u8 = 0x00;
/// What each button sends, in the order of `keys` in `part.json`.
const COMMANDS: [u8; 21] = [
    0x45, 0x46, 0x47, 0x44, 0x40, 0x43, 0x07, 0x15, 0x09, 0x16, 0x19, 0x0d, 0x0c, 0x18, 0x5e, 0x08,
    0x1c, 0x5a, 0x42, 0x52, 0x4a,
];

/// From one word of a button that is held to the next.
const AGAIN: Span = Span::from_ms(108);
/// The short flash, and the two darks after it that tell a bit.
const FLASH: Span = Span::from_ns(562_500);
const ONE: Span = Span::from_ns(1_687_500);
/// What holds its output up, and what pulls it down, in ohms.
const HIGH: f64 = 30_000.0;
const LOW: f64 = 100.0;

/// A word on its way through the air.
#[derive(Debug, Clone, Copy)]
struct Word {
    /// Its 32 bits, the lowest first; `None` for the one that says "still".
    bits: Option<u32>,
    /// How many times the light went on or off, and when it does again.
    changes: u8,
    next: Time,
}

impl Word {
    /// How many changes it has: two for the start and for each bit, and two
    /// for the last flash, which tells where the last bit ends.
    fn all(&self) -> u8 {
        if self.bits.is_some() { 68 } else { 4 }
    }

    /// The light goes on or off, and this is how long it stays so.
    fn change(&mut self) {
        self.changes += 1;
        self.next = self.next
            + match (self.changes, self.bits) {
                (1, _) => Span::from_ms(9),
                (2, Some(_)) => Span::from_us(4_500),
                (2, None) => Span::from_us(2_250),
                (n, Some(bits)) if n % 2 == 0 && bits >> ((n / 2 - 2) & 31) & 1 == 1 => ONE,
                _ => FLASH,
            };
    }
}

/// The receiver, and the remote pointed at it.
#[derive(Debug)]
pub struct Infrared {
    /// The button that was pressed last, and has yet to be sent.
    waits: Option<usize>,
    /// The one that is down.
    down: Option<usize>,
    word: Option<Word>,
    /// When the remote may begin another word.
    free: Time,
}

impl Infrared {
    /// Goes through all the light does until `at`, and says what it is then.
    fn until(&mut self, bench: &mut Bench, at: Time) {
        loop {
            if let Some(word) = &mut self.word {
                if word.next > at {
                    break;
                }
                word.change();
                if word.changes == word.all() {
                    self.word = None;
                }
            } else if self.free <= at && (self.waits.is_some() || self.down.is_some()) {
                let pressed = self.waits.take().and_then(|key| COMMANDS.get(key));
                let bits = pressed
                    .map(|command| u32::from_le_bytes([ADDRESS, !ADDRESS, *command, !*command]));
                self.word = Some(Word {
                    bits,
                    changes: 0,
                    next: self.free,
                });
                self.free = self.free + AGAIN;
            } else {
                break;
            }
        }
        if self.word.is_some_and(|word| word.changes % 2 == 1) {
            bench.pull(OUT, GND, LOW);
        } else {
            bench.pull(OUT, VCC, HIGH);
        }
        let has_more = self.waits.is_some() || self.down.is_some();
        match self.word {
            Some(word) => bench.wake_at(word.next),
            None if has_more => bench.wake_at(self.free),
            None => bench.sleep(),
        }
    }
}

impl Part for Infrared {
    fn new(_: &mut Bench) -> Self {
        Self {
            waits: None,
            down: None,
            word: None,
            free: Time::ZERO,
        }
    }

    // The remote has a battery of its own, and goes on with its word.
    fn fed(&mut self, bench: &mut Bench, at: Time, _: bool) {
        self.until(bench, at);
    }

    /// However soon it is let go, the remote sends a button once.
    fn pressed(&mut self, bench: &mut Bench, at: Time, key: usize, is_down: bool) {
        self.until(bench, at);
        if is_down {
            (self.waits, self.down) = (Some(key), Some(key));
            if self.word.is_none() {
                self.free = self.free.max(at);
            }
        } else if self.down == Some(key) {
            self.down = None;
        }
        self.until(bench, at);
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.until(bench, at);
    }
}

part!(Infrared);
