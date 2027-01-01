//! An LM75A on its small board, the CJMCU-75: how warm it is, and a leg that
//! tells by itself of too much, for a fan or an alarm.
//!
//! It measures ten times a second and keeps the last in a register. It
//! measures without an error: a real one is up to 2 °C out.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

const GND: Leg = Leg(3);
const OS: Leg = Leg(0);
/// What the transistor of OS is to the ground while it is on, in ohms.
const LOW: f64 = 50.0;

/// Its registers.
const TEMPERATURE: u8 = 0;
const CONFIG: u8 = 1;
const ENOUGH: u8 = 2;
const TOO_MUCH: u8 = 3;
/// In the second: that it rests, that OS tells until somebody reads, and that
/// it tells by being high.
const RESTS: u8 = 1;
const UNTIL_READ: u8 = 2;
const HIGH: u8 = 4;
/// How long it takes to measure, and how often it does.
const MEASURES: Span = Span::from_ms(10);
const EVERY: Span = Span::from_ms(100);

/// The sensor. What it is, and its two limits, are in eighths of a degree.
#[derive(Debug, Default)]
pub struct Lm75a {
    config: u8,
    warm: i16,
    enough: i16,
    too_much: i16,
    /// How many times in a row it was past the limit that it looks at.
    past: u8,
    /// Whether it waits to be cool enough, and not for too much.
    is_hot: bool,
    /// Whether OS tells.
    tells: bool,
    /// The register that is read and written, and which byte of it is next.
    register: u8,
    place: usize,
    /// What the master sent since it called: which register comes first.
    is_told: bool,
    high: u8,
    says: [u8; 2],
    asked: Asked,
}

impl Lm75a {
    fn restart(&mut self, bench: &mut Bench, at: Time) {
        let asked = std::mem::take(&mut self.asked);
        *self = Self {
            enough: 75 * 8,
            too_much: 80 * 8,
            asked,
            ..Self::default()
        };
        bench.wake_at(at + MEASURES);
    }

    /// Once more with what it measured: whether it is time to tell.
    fn judge(&mut self) {
        let is_past = if self.is_hot {
            self.warm < self.enough
        } else {
            self.warm > self.too_much
        };
        if !is_past {
            self.past = 0;
            return;
        }
        self.past += 1;
        let needed = [1, 2, 4, 6][usize::from(self.config >> 3 & 3)];
        if self.past >= needed {
            self.past = 0;
            self.is_hot = !self.is_hot;
            self.tells = self.is_hot || self.config & UNTIL_READ != 0;
        }
    }

    fn drive(&self, bench: &mut Bench) {
        if self.tells == (self.config & HIGH == 0) {
            bench.pull(OS, GND, LOW);
        } else {
            bench.let_go(OS);
        }
    }

    fn content(&self) -> [u8; 2] {
        match self.register {
            // Eleven bits, from the top.
            TEMPERATURE => (self.warm << 5).to_be_bytes(),
            CONFIG => [self.config; 2],
            // Nine.
            ENOUGH => (self.enough << 5).to_be_bytes(),
            _ => (self.too_much << 5).to_be_bytes(),
        }
    }

    fn write(&mut self, bench: &mut Bench, at: Time, byte: u8) {
        if self.register == CONFIG {
            let was = std::mem::replace(&mut self.config, byte & 0x1f);
            if byte & RESTS != 0 {
                bench.sleep();
            } else if was & RESTS != 0 {
                bench.wake_at(at + MEASURES);
            }
        } else if self.place == 0 {
            self.high = byte;
        } else if self.place == 1 {
            let limit = i16::from_be_bytes([self.high, byte & 0x80]) >> 5;
            match self.register {
                ENOUGH => self.enough = limit,
                TOO_MUCH => self.too_much = limit,
                _ => {}
            }
        }
        self.place += 1;
    }
}

impl Part for Lm75a {
    fn new(bench: &mut Bench) -> Self {
        let mut sensor = Self::default();
        sensor.restart(bench, Time::ZERO);
        sensor
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.restart(bench, at);
        if !is_fed {
            bench.sleep();
        }
        self.drive(bench);
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        (self.is_told, self.place) = (false, 0);
        if reads {
            self.says = self.content();
            if self.config & UNTIL_READ != 0 {
                self.tells = false;
                self.drive(bench);
            }
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        if std::mem::replace(&mut self.is_told, true) {
            self.write(bench, at, byte);
            self.drive(bench);
        } else {
            self.register = byte & 3;
        }
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        let byte = self.says[self.place % 2];
        self.place += 1;
        byte
    }

    #[allow(clippy::cast_possible_truncation)]
    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.warm = (bench.setting(0) * 8.0).round() as i16;
        self.judge();
        self.drive(bench);
        bench.wake_at(at + EVERY);
    }
}

part!(Lm75a);
