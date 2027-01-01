//! The DS18B20, which tells how warm it is on a wire that many share.
//!
//! The wire is pulled up by a resistor, and whoever asks is its master: it
//! holds the wire low for long to begin, and then for a moment for each bit,
//! whichever way the bit goes. Each sensor has a number of its own, 64 bits
//! that no other has, and is called by it.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

const GND: Leg = Leg(0);
const DQ: Leg = Leg(1);

/// Its setting, how warm it is, and its choice, which of them it is.
const WARM: usize = 0;
const NUMBER: usize = 0;

/// What it pulls the wire down by, in ohms: 0.4 V at 4 mA.
const PULLS: f64 = 100.0;
/// The wire held low for this long begins anew. A master is to hold it for
/// 480 µs, and the library everyone uses comes a hair short of them.
const RESET: Span = Span::from_us(470);
/// A bit is written in less than this. More, and less than a reset, is a
/// beginning that was too short.
const SLOT: Span = Span::from_us(120);
/// From the wire let go to its answer that it is there, and how long that is.
const WAITS: Span = Span::from_us(30);
const PRESENT: Span = Span::from_us(100);
/// When it looks at a bit that is written, from when the wire went low, and how
/// long it holds the wire for a zero that is read.
const LOOKS: Span = Span::from_us(30);
/// What it takes to measure with nine bits. Each bit more doubles it.
const MEASURES: Span = Span::from_us(93_750);
/// What it takes to write what it keeps with no power.
const KEEPS: Span = Span::from_ms(10);

/// The family every DS18B20 begins its number with.
const FAMILY: u8 = 0x28;
/// What it says before it ever measured: 85 degrees.
const UNTOLD: i16 = 0x0550;

/// What it does with the wire.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum State {
    /// Nothing, until the next reset.
    #[default]
    Rests,
    /// It waits to say that it is there, or is saying it.
    Greets { says: bool },
    /// A bit at a time, it takes a command for all: what came, and how many
    /// bits of it.
    Called { byte: u8, bits: u8 },
    /// It compares the number that comes with its own.
    Matches { bit: u8 },
    /// It says a bit of its number, then the same turned over, and hears which
    /// way the search goes on: 0, 1 and 2.
    Searched { bit: u8, turn: u8 },
    /// It says its number, alone on the wire.
    Named { bit: u8 },
    /// It takes a command for itself.
    Told { byte: u8, bits: u8 },
    /// It takes the three bytes that can be written.
    Takes { byte: u8, bits: u8 },
    /// It says the nine bytes it has.
    Says { bit: u8 },
    /// It says whether it is done with what takes it a while.
    Busy,
}

/// The sensor.
#[derive(Debug)]
pub struct Ds18b20 {
    state: State,
    /// The wire as it last saw it, and since when it is low.
    is_high: bool,
    fell: Time,
    /// Its number, the lowest bit first.
    name: u64,
    /// What it measured, and the three bytes that are written.
    warm: i16,
    written: [u8; 3],
    /// The same three, as it keeps them with no power.
    kept: [u8; 3],
    /// What it will have measured, and when.
    measures: Option<(Time, i16)>,
    /// Until when it writes what it keeps.
    keeps: Time,
    /// Whether what it last measured is out of the two alarms.
    alarms: bool,
    /// What it is saying, with the sum after it.
    says: [u8; 9],
    asked: Asked,
}

/// The sum the wire ends with, which finds what came wrong.
fn sum(bytes: &[u8]) -> u8 {
    let mut sum = 0_u8;
    for byte in bytes {
        sum ^= byte;
        for _ in 0..8 {
            sum = sum >> 1 ^ if sum & 1 == 1 { 0x8c } else { 0 };
        }
    }
    sum
}

/// The number of the sensor that is the `which`th, from 0.
fn name(which: usize) -> u64 {
    // Spread, as those of sensors that were bought together are not in a row.
    let serial = (which as u64 + 1).wrapping_mul(0x9e37_79b9_7f4b) & 0xffff_ffff_ffff;
    let mut bytes = (serial << 8 | u64::from(FAMILY)).to_le_bytes();
    bytes[7] = sum(&bytes[..7]);
    u64::from_le_bytes(bytes)
}

impl Ds18b20 {
    /// How many bits it measures with over nine, from 0 to 3.
    fn finer(&self) -> u8 {
        self.written[2] >> 5 & 3
    }

    /// Ends what it was measuring, if that took long enough.
    fn settles(&mut self, at: Time) {
        let Some((ends, warm)) = self.measures else {
            return;
        };
        if at < ends {
            return;
        }
        (self.measures, self.warm) = (None, warm);
        // Whole degrees, as both alarms are.
        let whole = warm >> 4;
        let [high, low] = [self.written[0], self.written[1]].map(|at| i16::from(at.cast_signed()));
        self.alarms = whole >= high || whole <= low;
    }

    fn is_busy(&self, at: Time) -> bool {
        self.measures.is_some() || at < self.keeps
    }

    /// The bit it says now, where it is the one to say one.
    fn bit(&self, at: Time) -> Option<bool> {
        let named = |bit: u8| self.name >> bit & 1 == 1;
        match self.state {
            State::Searched { bit, turn: 0 } | State::Named { bit } => Some(named(bit)),
            State::Searched { bit, turn: 1 } => Some(!named(bit)),
            State::Says { bit } => Some(self.says[usize::from(bit / 8)] >> (bit % 8) & 1 == 1),
            State::Busy => Some(!self.is_busy(at)),
            _ => None,
        }
    }

    /// Where it is once it said a bit.
    fn said(&mut self) {
        self.state = match self.state {
            State::Searched { bit, turn } => State::Searched {
                bit,
                turn: turn + 1,
            },
            State::Named { bit: 63 } => State::Told { byte: 0, bits: 0 },
            State::Named { bit } => State::Named { bit: bit + 1 },
            // After the last the wire is left high: all ones.
            State::Says { bit: 71 } => State::Rests,
            State::Says { bit } => State::Says { bit: bit + 1 },
            state => state,
        };
    }

    /// A bit was written.
    fn takes(&mut self, bench: &mut Bench, at: Time, one: bool) {
        let named = |bit: u8| self.name >> bit & 1 == 1;
        let onto = |byte: u8| byte >> 1 | u8::from(one) << 7;
        self.state = match self.state {
            State::Called { byte, bits: 7 } => self.greeted(onto(byte)),
            State::Called { byte, bits } => State::Called {
                byte: onto(byte),
                bits: bits + 1,
            },
            State::Matches { bit } | State::Searched { bit, .. } if named(bit) != one => {
                State::Rests
            }
            State::Matches { bit: 63 } | State::Searched { bit: 63, .. } => {
                State::Told { byte: 0, bits: 0 }
            }
            State::Matches { bit } => State::Matches { bit: bit + 1 },
            State::Searched { bit, .. } => State::Searched {
                bit: bit + 1,
                turn: 0,
            },
            State::Told { byte, bits: 7 } => self.told(bench, at, onto(byte)),
            State::Told { byte, bits } => State::Told {
                byte: onto(byte),
                bits: bits + 1,
            },
            State::Takes { byte, bits } => self.written(onto(byte), bits),
            state => state,
        };
    }

    /// A command that every sensor on the wire hears.
    fn greeted(&self, command: u8) -> State {
        match command {
            0x33 => State::Named { bit: 0 },
            0x55 => State::Matches { bit: 0 },
            0xcc => State::Told { byte: 0, bits: 0 },
            0xf0 => State::Searched { bit: 0, turn: 0 },
            0xec if self.alarms => State::Searched { bit: 0, turn: 0 },
            _ => State::Rests,
        }
    }

    /// A command for this one.
    #[allow(clippy::cast_possible_truncation)]
    fn told(&mut self, bench: &mut Bench, at: Time, command: u8) -> State {
        match command {
            0x44 => {
                let finer = self.finer();
                let warm = (bench.setting(WARM).clamp(-55.0, 125.0) * 16.0).round() as i16;
                // The bits it did not measure stay at zero.
                let warm = warm & (-1_i16 << (3 - finer));
                let takes = Span::from_ps(MEASURES.as_ps() << finer);
                self.measures = Some((at + takes, warm));
                State::Busy
            }
            0x4e => State::Takes { byte: 0, bits: 0 },
            0xbe => {
                let [low, high] = self.warm.to_le_bytes();
                let [hot, cold, config] = self.written;
                let says = [low, high, hot, cold, config, 0xff, 0x0c, 0x10];
                self.says[..8].copy_from_slice(&says);
                self.says[8] = sum(&says);
                if self.measures.is_some() {
                    self.asked.too_soon += 1;
                } else {
                    self.asked.answered += 1;
                }
                bench.show(&self.asked);
                State::Says { bit: 0 }
            }
            0x48 => {
                self.kept = self.written;
                self.keeps = at + KEEPS;
                State::Busy
            }
            0xb8 => {
                self.written = self.kept;
                State::Busy
            }
            // It is fed by a leg of its own, which it says by ones.
            _ => State::Rests,
        }
    }

    /// A bit of the three bytes that can be written came.
    fn written(&mut self, byte: u8, bits: u8) -> State {
        let bits = bits + 1;
        if bits % 8 == 0 {
            let which = usize::from(bits / 8 - 1);
            // Of the last only two bits are its own.
            let byte = if which == 2 { byte & 0x60 | 0x1f } else { byte };
            self.written[which] = byte;
        }
        if bits == 24 {
            State::Rests
        } else {
            State::Takes { byte, bits }
        }
    }
}

impl Part for Ds18b20 {
    fn new(bench: &mut Bench) -> Self {
        // As they come: the alarms at 75 and 70 degrees, and all twelve bits.
        let kept = [0x4b, 0x46, 0x7f];
        Self {
            state: State::Rests,
            is_high: false,
            fell: Time::ZERO,
            name: name(bench.chosen(NUMBER)),
            warm: UNTOLD,
            written: kept,
            kept,
            measures: None,
            keeps: Time::ZERO,
            alarms: false,
            says: [0; 9],
            asked: Asked::default(),
        }
    }

    fn set(&mut self, bench: &mut Bench) {
        self.name = name(bench.chosen(NUMBER));
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, _: bool) {
        // What it does not keep it forgets.
        self.state = State::Rests;
        (self.is_high, self.fell) = (bench.is_high(DQ), at);
        (self.warm, self.written) = (UNTOLD, self.kept);
        (self.measures, self.keeps, self.alarms) = (None, at, false);
        bench.sleep();
        bench.let_go(DQ);
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        let is_high = bench.is_high(DQ);
        if is_high == self.is_high {
            return;
        }
        self.is_high = is_high;
        self.settles(at);
        if !is_high {
            self.fell = at;
            match self.bit(at) {
                // A one is the wire left alone.
                Some(true) => self.said(),
                Some(false) => {
                    bench.pull(DQ, GND, PULLS);
                    bench.wake_at(at + LOOKS);
                }
                // It talks, or nobody talks to it.
                None if matches!(self.state, State::Rests | State::Greets { .. }) => {}
                None => bench.wake_at(at + LOOKS),
            }
            return;
        }
        let low = at - self.fell;
        if low >= RESET {
            self.state = State::Greets { says: false };
            bench.let_go(DQ);
            bench.wake_at(at + WAITS);
        } else if low > SLOT && !matches!(self.state, State::Greets { .. }) {
            self.state = State::Rests;
            self.asked.too_short += 1;
            bench.show(&self.asked);
        }
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        match self.state {
            State::Greets { says: false } => {
                self.state = State::Greets { says: true };
                bench.pull(DQ, GND, PULLS);
                bench.wake_at(at + PRESENT);
            }
            State::Greets { says: true } => {
                self.state = State::Called { byte: 0, bits: 0 };
                bench.let_go(DQ);
            }
            _ if self.bit(self.fell) == Some(false) => {
                bench.let_go(DQ);
                self.said();
            }
            _ => self.takes(bench, at, bench.is_high(DQ)),
        }
    }
}

part!(Ds18b20);
