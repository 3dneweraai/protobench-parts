//! An INA219 on its small board, with a resistor of 0.1 Ω that the current
//! goes through: by how little is lost on it, it tells how much that is, and
//! at how many volts.
//!
//! It works the amperes and the watts out by itself, with a number that the
//! sketch gives it first. It measures without an error: a real one is up to
//! 1 % out.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

const PLUS: Leg = Leg(0);
const MINUS: Leg = Leg(1);
const GND: Leg = Leg(4);

/// Its registers, and what the first is as it starts.
const CONFIG: u8 = 0;
const SHUNT: u8 = 1;
const BUS: u8 = 2;
const POWER: u8 = 3;
const CURRENT: u8 = 4;
const SCALE: u8 = 5;
const FRESH: u16 = 0x399f;
/// In the first: to begin again.
const AGAIN: u16 = 1 << 15;
/// In the volts: that there is a new measure, and that the amperes did not
/// fit.
const IS_NEW: u16 = 1 << 1;
const OVERFLOWS: u16 = 1;

/// The meter.
#[derive(Debug)]
pub struct Ina219 {
    config: u16,
    scale: u16,
    /// What is lost on its resistor, in hundredths of a millivolt, and the
    /// volts after it, in steps of 4 mV.
    shunt: i16,
    bus: u16,
    is_new: bool,
    register: u8,
    place: usize,
    is_told: bool,
    high: u8,
    says: [u8; 2],
    asked: Asked,
}

impl Ina219 {
    fn fresh() -> Self {
        Self {
            config: FRESH,
            scale: 0,
            shunt: 0,
            bus: 0,
            is_new: false,
            register: CONFIG,
            place: 0,
            is_told: false,
            high: 0,
            says: [0; 2],
            asked: Asked::default(),
        }
    }

    /// Whether it measures each of the two, what is lost and the volts. With
    /// neither it rests, and what it measured stays.
    fn looks(&self) -> [bool; 2] {
        [self.config & 1 != 0, self.config & 2 != 0]
    }

    /// How long a measure of each takes, by how finely and how many times it
    /// was told to look.
    fn takes(&self) -> Span {
        let one = |told: u16| match told & 0xf {
            fine @ (0..=7) => [84, 148, 276, 532][usize::from(fine & 3)],
            times => 532 << (times & 7),
        };
        let [shunt, bus] = self.looks();
        let us = u64::from(shunt) * one(self.config >> 3) + u64::from(bus) * one(self.config >> 7);
        Span::from_us(us)
    }

    fn begin(&mut self, bench: &mut Bench, at: Time) {
        if self.looks() == [false; 2] {
            bench.sleep();
        } else {
            bench.wake_at(at + self.takes());
        }
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn measure(&mut self, bench: &Bench) {
        let [shunt, bus] = self.looks();
        if shunt {
            let most = 4_000 << (self.config >> 11 & 3);
            let lost = (bench.volts(PLUS) - bench.volts(MINUS)) * 1e5;
            self.shunt = (lost.round() as i16).clamp(-most, most);
        }
        if bus {
            let most = if self.config & 1 << 13 == 0 {
                4_000
            } else {
                8_000
            };
            let volts = bench.volts(MINUS) - bench.volts(GND);
            self.bus = ((volts / 0.004 + 1e-6) as u16).min(most);
        }
        self.is_new = true;
    }

    /// What it makes of the two: the amperes, in steps that the sketch chose,
    /// and the watts, in steps of twenty of those.
    fn worked_out(&self) -> (Option<i16>, u16) {
        let current = i32::from(self.shunt) * i32::from(self.scale) / 4_096;
        let fits = i16::try_from(current).ok();
        let power = current.unsigned_abs() * u32::from(self.bus) / 5_000;
        (fits, u16::try_from(power).unwrap_or(u16::MAX))
    }

    fn content(&self) -> u16 {
        let (current, power) = self.worked_out();
        match self.register {
            CONFIG => self.config,
            SHUNT => self.shunt.cast_unsigned(),
            BUS => {
                let is_new = if self.is_new { IS_NEW } else { 0 };
                let overflows = if current.is_none() { OVERFLOWS } else { 0 };
                self.bus << 3 | is_new | overflows
            }
            POWER => power,
            CURRENT => current.unwrap_or(i16::MAX).cast_unsigned(),
            SCALE => self.scale,
            _ => 0,
        }
    }

    fn write(&mut self, bench: &mut Bench, at: Time, word: u16) {
        match self.register {
            CONFIG if word & AGAIN != 0 => {
                let (asked, register) = (std::mem::take(&mut self.asked), self.register);
                *self = Self {
                    asked,
                    register,
                    is_told: true,
                    ..Self::fresh()
                };
                self.begin(bench, at);
            }
            CONFIG => {
                (self.config, self.is_new) = (word, false);
                self.begin(bench, at);
            }
            // Its last bit is always 0.
            SCALE => self.scale = word & !1,
            _ => {}
        }
    }
}

impl Part for Ina219 {
    fn new(_: &mut Bench) -> Self {
        Self::fresh()
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        let asked = std::mem::take(&mut self.asked);
        *self = Self {
            asked,
            ..Self::fresh()
        };
        bench.sleep();
        if is_fed {
            self.begin(bench, at);
        }
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        (self.is_told, self.place) = (false, 0);
        if reads {
            self.says = self.content().to_be_bytes();
            // Whoever reads the watts took note of all of it.
            self.is_new &= self.register != POWER;
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        if !std::mem::replace(&mut self.is_told, true) {
            self.register = byte;
        } else if self.place % 2 == 0 {
            self.high = byte;
            self.place += 1;
        } else {
            self.place += 1;
            self.write(bench, at, u16::from_be_bytes([self.high, byte]));
        }
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        let byte = self.says[self.place % 2];
        self.place += 1;
        byte
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.measure(bench);
        // The third bit is to go on, and without it once is once.
        if self.config & 4 != 0 {
            self.begin(bench, at);
        }
    }
}

part!(Ina219);
