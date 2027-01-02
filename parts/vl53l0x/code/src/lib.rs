//! A VL53L0X on its small board: how far something is, by how long light takes
//! to go there and come back.
//!
//! Most of what its libraries write in it is in no datasheet: it is kept, and
//! read back as it was. What is here is what they go by: who it is, the
//! detectors it was made with, its two calibrations, how long a measure takes,
//! and what it says of each. It measures without an error: a real one is some
//! 3 % out, and more in the sun.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

const GND: Leg = Leg(4);
const READY_LEG: Leg = Leg(1);
const OFF: Leg = Leg(0);

/// Its registers, those that are more than what was written there.
const START: u8 = 0x00;
const SEQUENCE: u8 = 0x01;
const PERIOD: u8 = 0x04;
const TOO_NEAR: u8 = 0x0c;
const TOO_FAR: u8 = 0x0e;
const FINE: u8 = 0x09;
const TELLS: u8 = 0x0a;
const CLEARS: u8 = 0x0b;
const TOLD: u8 = 0x13;
const RESULT: u8 = 0x14;
const LEAST: u8 = 0x44;
const CHECK_STEPS: u8 = 0x46;
const PRE_PERIOD: u8 = 0x50;
const PRE_STEPS: u8 = 0x51;
const LAST_PERIOD: u8 = 0x70;
const LAST_STEPS: u8 = 0x71;
const POLARITY: u8 = 0x84;
const ADDRESS: u8 = 0x8a;
const REFERENCE: u8 = 0xb0;
const WHO: u8 = 0xc0;
const CLOCK: u8 = 0xf8;
const PAGE: u8 = 0xff;
/// On its second page: how much its own light gives the detectors it keeps to
/// compare with.
const OWN_LIGHT: u8 = 0xb6;
/// On another: to ask for what it was made with, which of it, and the answer.
const ASKS: u8 = 0x83;
const ANSWERS: u8 = 0x90;
const WHICH: u8 = 0x94;
/// What it says where nothing comes back.
const NOTHING: u16 = 8_190;
/// How many millions of times a second the light of something white that is a
/// meter away is seen, and with how many detectors it looks.
const SEEN: f64 = 1.0;
const DETECTORS: u16 = 176 << 8;

/// How it measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    Once,
    /// One after the other, or with a rest in between.
    Over,
    Timed,
}

/// The sensor.
#[derive(Debug)]
pub struct Vl53l0x {
    /// Three pages: what everybody uses, the second, and what it was made with.
    pages: [[u8; 256]; 3],
    page: usize,
    how: Option<How>,
    /// What it was told to do as it started: to measure, or to calibrate.
    started: u8,
    pointer: u8,
    is_told: bool,
    asked: Asked,
}

fn steps(word: u16) -> u64 {
    let [times, count] = word.to_be_bytes();
    (u64::from(count) << times.min(16)) + 1
}

impl Vl53l0x {
    fn fresh() -> Self {
        let mut pages = [[0; 256]; 3];
        for (at, byte) in [
            (SEQUENCE, 0xff),
            (CHECK_STEPS, 0x25),
            (PRE_PERIOD, 0x06),
            (PRE_STEPS + 1, 0x96),
            (LAST_PERIOD, 0x04),
            (LAST_STEPS, 0x01),
            (LAST_STEPS + 1, 0xfe),
            (LEAST + 1, 0x20),
            (POLARITY, 0x01),
            (ADDRESS, 0x29),
            (WHO, 0xee),
            (WHO + 1, 0xaa),
            (WHO + 2, 0x10),
            (CLOCK, 0x04),
            (CLOCK + 1, 0x50),
        ] {
            pages[0][usize::from(at)] = byte;
        }
        pages[0][usize::from(REFERENCE)..][..6]
            .copy_from_slice(&[0xff, 0xff, 0xff, 0xff, 0xff, 0x0f]);
        pages[1][0x91] = 0x3c;
        Self {
            pages,
            page: 0,
            how: None,
            started: 0,
            pointer: 0,
            is_told: false,
            asked: Asked::default(),
        }
    }

    fn is_off(bench: &Bench) -> bool {
        !bench.is_high(OFF)
    }

    fn byte(&self, at: u8) -> u8 {
        self.pages[0][usize::from(at)]
    }

    fn word(&self, at: u8) -> u16 {
        u16::from_be_bytes([self.byte(at), self.byte(at + 1)])
    }

    fn put(&mut self, page: usize, at: u8, word: u16) {
        self.pages[page][usize::from(at)..][..2].copy_from_slice(&word.to_be_bytes());
    }

    /// How long a measure takes, by each of its steps that is on.
    fn takes(&self) -> Span {
        // A step of its light, in nanoseconds, by the period it has.
        let step = |period: u8| (2_304 * ((u64::from(period) + 1) * 2) * 1_655 + 500) / 1_000;
        let (pre, last) = (step(self.byte(PRE_PERIOD)), step(self.byte(LAST_PERIOD)));
        let is = |bit: u8| self.byte(SEQUENCE) >> bit & 1 == 1;
        let check = (u64::from(self.byte(CHECK_STEPS)) + 1) * pre / 1_000;
        let before = steps(self.word(PRE_STEPS));
        let mut us = 1_910 + 960;
        if is(4) {
            us += check + 590;
        }
        if is(3) {
            us += 2 * (check + 690);
        } else if is(2) {
            us += check + 660;
        }
        if is(6) {
            us += before * pre / 1_000 + 660;
        }
        if is(7) {
            let both = steps(self.word(LAST_STEPS));
            let alone = both.saturating_sub(if is(6) { before } else { 0 });
            us += alone * last / 1_000 + 550;
        }
        Span::from_us(us)
    }

    /// From one measure to the next, when it was told how long.
    fn period(&self) -> Span {
        let [high, low] = [self.word(PERIOD), self.word(PERIOD + 2)].map(u64::from);
        // So many steps of its slow clock, which has as many in a millisecond
        // as it says.
        let clock = u64::from(self.word(CLOCK)).max(1);
        Span::from_us((high << 16 | low) * 1_000 / clock).max(self.takes())
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn measure(&mut self, bench: &Bench) {
        let far = bench.setting(0);
        let meters = (far / 1_000.0).max(0.03);
        let seen = (SEEN / (meters * meters)).min(60.0);
        let rate = (seen * 128.0) as u16;
        // What comes back has to be more than it was told.
        let is_seen = rate >= self.word(LEAST);
        let (status, mut said) = if is_seen {
            (0x0b << 3, far.round() as u16)
        } else {
            (0x09 << 3, NOTHING)
        };
        if self.byte(FINE) & 1 == 1 {
            said <<= 2;
        }
        self.pages[0][usize::from(RESULT)] = status | 1;
        self.put(0, RESULT + 2, DETECTORS);
        self.put(0, RESULT + 6, rate);
        self.put(0, RESULT + 8, 6);
        self.put(0, RESULT + 10, said);
        // Its own light, by how many of those it compares with are on.
        let all = self.pages[0][usize::from(REFERENCE)..][..6].iter();
        let on: u32 = all.map(|byte| byte.count_ones()).sum();
        self.put(1, OWN_LIGHT, u16::try_from(on * 0x0200).unwrap_or(u16::MAX));
        // Whether there is something to tell, by what it was told to look for.
        let far = u32::from(said);
        let [near, much] = [TOO_NEAR, TOO_FAR].map(|at| u32::from(self.word(at) & 0xfff) * 2);
        let tells = match self.byte(TELLS) & 7 {
            1 => far < much,
            2 => far > near,
            3 => far < much || far > near,
            4 => true,
            _ => false,
        };
        if tells {
            self.pages[0][usize::from(TOLD)] = self.byte(TELLS) & 7;
        }
    }

    fn ring(&self, bench: &mut Bench) {
        // Its leg is low while it tells, or the other way around.
        let tells = self.byte(TOLD) & 7 != 0;
        if !Self::is_off(bench) && tells != (self.byte(POLARITY) & 0x10 != 0) {
            bench.pull(READY_LEG, GND, 40.0);
        } else {
            bench.let_go(READY_LEG);
        }
    }

    fn start(&mut self, bench: &mut Bench, at: Time, byte: u8) {
        self.started = byte;
        self.how = match byte & 0x0f {
            // Told to begin while it goes on, it stops.
            1 if matches!(self.how, Some(How::Over | How::Timed)) => None,
            1 => Some(How::Once),
            2 => Some(How::Over),
            4 => Some(How::Timed),
            _ => None,
        };
        match self.how {
            Some(_) => bench.wake_at(at + self.takes()),
            None => bench.sleep(),
        }
    }

    /// Looks up what it was made with: the detectors it compares with that are
    /// good, and how many of them to use.
    fn look_up(&mut self) {
        let answer: [u8; 4] = match self.pages[2][usize::from(WHICH)] {
            0x6b => [0, 0, 5, 0],
            0x24 => [0xff; 4],
            0x25 => [0xff, 0x0f, 0, 0],
            // Its model, and its maker's numbers for it.
            0x02 => [1, 0, 0, 0],
            0x7b => [0x10, 0, 0, 0],
            _ => [0; 4],
        };
        self.pages[2][usize::from(ANSWERS)..][..4].copy_from_slice(&answer);
        self.pages[2][usize::from(ASKS)] = 1;
    }

    fn write(&mut self, bench: &mut Bench, at: Time, byte: u8) {
        if self.pointer == PAGE {
            self.page = usize::from(byte).min(2);
            return;
        }
        if self.page == 2 {
            self.pages[2][usize::from(self.pointer)] = byte;
            if self.pointer == ASKS && byte == 0 {
                self.look_up();
            }
            return;
        }
        if self.page == 0 {
            match self.pointer {
                START => return self.start(bench, at, byte),
                CLEARS => {
                    self.pages[0][usize::from(TOLD)] = 0;
                    return self.ring(bench);
                }
                ADDRESS if byte & 0x7f != 0x29 => {
                    return bench.refuse("a VL53L0X that is given another address");
                }
                TOLD..0x20 | WHO..=0xc2 => return,
                _ => {}
            }
        }
        self.pages[self.page][usize::from(self.pointer)] = byte;
        if self.pointer == POLARITY {
            self.ring(bench);
        }
    }

    fn restart(&mut self, bench: &mut Bench) {
        let asked = std::mem::take(&mut self.asked);
        *self = Self {
            asked,
            ..Self::fresh()
        };
        bench.sleep();
        bench.let_go(READY_LEG);
    }
}

impl Part for Vl53l0x {
    fn new(_: &mut Bench) -> Self {
        Self::fresh()
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, _: bool) {
        self.restart(bench);
    }

    fn heard(&mut self, bench: &mut Bench, _: Time) {
        if Self::is_off(bench) {
            self.restart(bench);
        }
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        self.is_told = false;
        if reads && !Self::is_off(bench) {
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        if Self::is_off(bench) {
            return false;
        }
        if std::mem::replace(&mut self.is_told, true) {
            self.write(bench, at, byte);
            self.pointer = self.pointer.wrapping_add(1);
        } else {
            self.pointer = byte;
        }
        true
    }

    fn give(&mut self, bench: &mut Bench, _: Time) -> u8 {
        if Self::is_off(bench) {
            return 0xff;
        }
        let at = usize::from(self.pointer);
        self.pointer = self.pointer.wrapping_add(1);
        self.pages[self.page][at]
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        if self.started & 0x40 != 0 || self.byte(SEQUENCE) & 0xc0 == 0 {
            // A calibration measures nothing, and says that it is done.
            self.pages[0][usize::from(TOLD)] = 4;
        } else {
            self.measure(bench);
        }
        self.ring(bench);
        match self.how {
            Some(How::Over) => bench.wake_at(at + self.takes()),
            Some(How::Timed) => bench.wake_at(at + self.period()),
            _ => {
                self.how = None;
                bench.sleep();
            }
        }
    }
}

part!(Vl53l0x);
