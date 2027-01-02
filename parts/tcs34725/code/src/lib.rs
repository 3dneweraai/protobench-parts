//! A TCS34725 on its small board, with the white LED that lights what is in
//! front of it: how much red, green and blue comes back, and how much in all.
//!
//! What is in front is as red, as green and as blue as a hand says, and there
//! is the light of the room besides. It counts without an error, and its three
//! colors tell one from another better than those of a real one, where each
//! lets a little of the others by.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

/// Its legs: what feeds it, ground, the 3.3 V that its regulator gives, the one
/// that tells, and the one that turns the LED off.
const VIN: Leg = Leg(0);
const GND: Leg = Leg(1);
const LOW_SUPPLY: Leg = Leg(2);
const INT: Leg = Leg(5);
const LED: Leg = Leg(6);
/// What is set by hand: the red, the green and the blue of what is in front,
/// and the light of the room.
const LUX: usize = 3;

/// In the byte that says which register: that it is a command, and that it is
/// one of those that do something at once.
const COMMAND: u8 = 1 << 7;
const KIND: u8 = 3 << 5;
const GOES_ON: u8 = 1 << 5;
const DOES: u8 = 3 << 5;
const CLEARS: u8 = 6;

const ENABLE: u8 = 0;
const LONG: u8 = 1;
const WAITS: u8 = 3;
const LOW: u8 = 4;
const HIGH: u8 = 6;
const PERSISTS: u8 = 0x0c;
const CONFIG: u8 = 0x0d;
const GAIN: u8 = 0x0f;
const WHO: u8 = 0x12;
const STATUS: u8 = 0x13;
const DATA: u8 = 0x14;
/// How many of its registers are written.
const WRITTEN: usize = 16;
/// In the first: to be on, to measure, to wait in between, and to tell.
const IS_ON: u8 = 1;
const MEASURES: u8 = 1 << 1;
const RESTS: u8 = 1 << 3;
const TELLS: u8 = 1 << 4;

/// In what it says of itself: there is a measure, and it has something to tell.
const IS_READY: u8 = 1;
const RINGS: u8 = 1 << 4;

/// A step of its time, in microseconds.
const STEP: u64 = 2_400;
/// What a millisecond counts of something white lit by the LED, and of a room
/// of one lux, with no gain. The second is what its own sums of lux go by.
const WHITE: f64 = 16.0;
const ROOM: f64 = 0.004_66;

/// The sensor.
#[derive(Debug)]
pub struct Tcs34725 {
    registers: [u8; WRITTEN],
    /// All of the light, and its red, green and blue.
    counts: [u16; 4],
    status: u8,
    /// How many measures in a row were out of its limits.
    out: u8,
    pointer: u8,
    goes_on: bool,
    is_told: bool,
    asked: Asked,
}

impl Tcs34725 {
    fn fresh() -> Self {
        let mut registers = [0; WRITTEN];
        (registers[1], registers[3]) = (0xff, 0xff);
        Self {
            registers,
            counts: [0; 4],
            status: 0,
            out: 0,
            pointer: 0,
            goes_on: false,
            is_told: false,
            asked: Asked::default(),
        }
    }

    /// Its regulator gives 3.3 V, or what it gets when that is less.
    fn regulate(bench: &mut Bench) {
        let volts = (bench.volts(VIN) - bench.volts(GND)).clamp(0.0, 3.3);
        bench.pull_above(LOW_SUPPLY, GND, volts, 0.5);
    }

    fn is(&self, bit: u8) -> bool {
        self.registers[usize::from(ENABLE)] & bit != 0
    }

    /// So many steps as a register says, which counts up to 256.
    fn steps(&self, register: u8) -> u64 {
        256 - u64::from(self.registers[usize::from(register)])
    }

    fn begin(&mut self, bench: &mut Bench, at: Time) {
        if !self.is(IS_ON) || !self.is(MEASURES) {
            return bench.sleep();
        }
        let long = if self.registers[usize::from(CONFIG)] & 2 == 0 {
            1
        } else {
            12
        };
        let waits = if self.is(RESTS) {
            self.steps(WAITS) * long
        } else {
            0
        };
        bench.wake_at(at + Span::from_us(STEP * (1 + waits + self.steps(LONG))));
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn measure(&mut self, bench: &Bench) {
        let steps = self.steps(LONG);
        #[allow(clippy::cast_precision_loss)]
        let ms = (steps * STEP) as f64 / 1_000.0;
        let gain = [1.0, 4.0, 16.0, 60.0][usize::from(self.registers[usize::from(GAIN)] & 3)];
        let lit = if bench.is_high(LED) { WHITE } else { 0.0 } + bench.setting(LUX) * ROOM;
        let colors = [0, 1, 2].map(|which| bench.setting(which) / 255.0 * lit * ms * gain);
        // It counts 1,024 in a step, and no more than two bytes hold.
        let most = (steps * 1_024).min(65_535) as u16;
        let count = |light: f64| ((light + 0.5) as u64).min(u64::from(most)) as u16;
        let [red, green, blue] = colors;
        self.counts = [red + green + blue, red, green, blue].map(count);
        self.status |= IS_READY;
    }

    /// Whether all of the light is out of its limits, for as many times in a row
    /// as it was told.
    fn look(&mut self, bench: &mut Bench) {
        let limit = |at: u8| {
            let at = usize::from(at);
            u16::from_le_bytes([self.registers[at], self.registers[at + 1]])
        };
        let is_out = self.counts[0] < limit(LOW) || self.counts[0] > limit(HIGH);
        self.out = if is_out {
            self.out.saturating_add(1)
        } else {
            0
        };
        let times = match self.registers[usize::from(PERSISTS)] & 0xf {
            few @ 0..4 => few,
            many => (many - 3) * 5,
        };
        if self.out >= times {
            self.status |= RINGS;
        }
        self.ring(bench);
    }

    fn ring(&self, bench: &mut Bench) {
        if self.status & RINGS != 0 && self.is(TELLS) {
            bench.pull(INT, GND, 40.0);
        } else {
            bench.let_go(INT);
        }
    }

    /// Goes on to the next one, or stays. A count is two bytes, read as one
    /// word, so to stay there is to give one of them and then the other: the
    /// library of Adafruit asks for no more, and gets both.
    fn next(&mut self) {
        if self.goes_on {
            self.pointer = (self.pointer + 1) & 0x1f;
        } else if (DATA..=0x1b).contains(&self.pointer) {
            self.pointer ^= 1;
        }
    }
}

impl Part for Tcs34725 {
    fn new(bench: &mut Bench) -> Self {
        Self::regulate(bench);
        Self::fresh()
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, _: bool) {
        let asked = std::mem::take(&mut self.asked);
        *self = Self {
            asked,
            ..Self::fresh()
        };
        bench.sleep();
        Self::regulate(bench);
        self.ring(bench);
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        self.is_told = false;
        if reads {
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        if !std::mem::replace(&mut self.is_told, true) {
            if byte & COMMAND == 0 {
                // Without that bit it is nothing to it.
            } else if byte & KIND == DOES {
                if byte & 0x1f == CLEARS {
                    self.status &= !RINGS;
                    self.ring(bench);
                }
            } else {
                (self.pointer, self.goes_on) = (byte & 0x1f, byte & KIND == GOES_ON);
            }
            return true;
        }
        if let Some(register) = self.registers.get_mut(usize::from(self.pointer)) {
            let was = std::mem::replace(register, byte);
            if self.pointer == ENABLE {
                if (was ^ byte) & (IS_ON | MEASURES) != 0 {
                    self.status &= !IS_READY;
                    self.begin(bench, at);
                }
                self.ring(bench);
            }
        }
        self.next();
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        let byte = match self.pointer {
            WHO => 0x44,
            STATUS => self.status,
            at @ DATA..=0x1b => {
                let at = usize::from(at - DATA);
                self.counts[at / 2].to_le_bytes()[at % 2]
            }
            at => self.registers.get(usize::from(at)).copied().unwrap_or(0),
        };
        self.next();
        byte
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.measure(bench);
        self.look(bench);
        self.begin(bench, at);
    }
}

part!(Tcs34725);
