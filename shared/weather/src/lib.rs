//! What the BMP280 and the BME280 do alike: they measure how warm the air is
//! and how hard it presses, and the second how damp it is too, and say it on an
//! I²C bus.
//!
//! It measures when it is told to and not when it is read: who reads it before
//! it is done gets what was there before. It measures without an error: a real
//! one is up to a degree and a hectopascal out, no two by the same. The heat of
//! the chip itself is not here either, which warms a real one on its board by a
//! degree or more.

mod scale;

use protobench_part::{Asked, Bench, Leg, Span, Time};
use scale::{DAMP, OWN, SKIPPED, SKIPPED_DAMP};

/// Its registers, by the names of its map.
const CALIBRATION: u8 = 0x88;
const DAMP_FIRST: u8 = 0xa1;
const ID: u8 = 0xd0;
const RESET: u8 = 0xe0;
const DAMP_REST: u8 = 0xe1;
const CTRL_HUM: u8 = 0xf2;
const STATUS: u8 = 0xf3;
const CTRL_MEAS: u8 = 0xf4;
const CONFIG: u8 = 0xf5;
const DATA: u8 = 0xf7;
const LAST: u8 = 0xfe;
/// What is written to [`RESET`] for it to begin again.
const AGAIN: u8 = 0xb6;
/// In [`STATUS`]: that it measures, and that it still reads its own numbers.
const MEASURES: u8 = 0x08;
const COPIES: u8 = 0x01;
/// How long that takes it after it is turned on.
const WAKES: Span = Span::from_ms(2);

/// How many times it measures each thing, by what it was told: each time more
/// is less noise and more time.
const fn times(told: u8) -> u64 {
    match told & 7 {
        0 => 0,
        n @ 1..=4 => 1 << (n - 1),
        _ => 16,
    }
}

/// One of them, by its place in what it is set to: the temperature, the
/// pressure and then, in a BME280, the humidity.
#[derive(Debug)]
pub struct Weather {
    /// Whether it is a BME280.
    is_damp: bool,
    /// What it was told: what to measure and when, and of the humidity, which
    /// counts only once the other is told.
    control: u8,
    config: u8,
    damp: u8,
    damp_next: u8,
    /// What is read for the air as it is.
    air: [u32; 3],
    /// What it measured last, as its registers have it.
    measured: [u32; 3],
    /// What its filter has of the temperature and the pressure.
    smooth: Option<[f64; 2]>,
    /// When it began to measure, and when it is done.
    measures: Option<(Time, Time)>,
    /// Until when it reads its own numbers.
    copies: Time,
    /// Where the next byte is read, and whether the master has yet to say it.
    pointer: u8,
    is_told: bool,
    /// What it had measured when the master called: what is read in one talk is
    /// of one time.
    latched: [u8; 8],
    asked: Asked,
}

impl Weather {
    /// One as it is out of its box.
    #[must_use]
    pub fn new(bench: &Bench, is_damp: bool) -> Self {
        let mut sensor = Self {
            is_damp,
            control: 0,
            config: 0,
            damp: 0,
            damp_next: 0,
            air: [0; 3],
            measured: [0; 3],
            smooth: None,
            measures: None,
            copies: Time::ZERO,
            pointer: 0,
            is_told: false,
            latched: [0; 8],
            asked: Asked::default(),
        };
        sensor.set(bench);
        sensor.restart(Time::ZERO);
        sensor
    }

    /// The air is another.
    pub fn set(&mut self, bench: &Bench) {
        let damp = self.is_damp.then(|| bench.setting(2));
        self.air = scale::read(bench.setting(0), bench.setting(1), damp);
    }

    /// Its power came or went, and it forgets.
    pub fn fed(&mut self, bench: &mut Bench, at: Time) {
        self.restart(at);
        (self.pointer, self.is_told) = (0, false);
        bench.sleep();
    }

    fn restart(&mut self, at: Time) {
        (self.control, self.config) = (0, 0);
        (self.damp, self.damp_next) = (0, 0);
        self.measured = [SKIPPED, SKIPPED, SKIPPED_DAMP];
        (self.smooth, self.measures) = (None, None);
        self.copies = at + WAKES;
    }

    /// How long it takes to measure what it was told, as it usually does: a
    /// millisecond, and two for each time it looks at each thing.
    fn takes(&self) -> Span {
        let [warm, pressed, damp] = [self.control >> 5, self.control >> 2, self.damp].map(times);
        let half = |times: u64| u64::from(times > 0) * 500;
        let us = 1_000 + 2_000 * (warm + pressed + damp) + half(pressed) + half(damp);
        Span::from_us(us)
    }

    /// How long it rests from one measure to the next, when it goes on by
    /// itself.
    fn rests(&self) -> Span {
        Span::from_us(match (self.config >> 5, self.is_damp) {
            (0, _) => 500,
            (n @ 1..=5, _) => 62_500 << (n - 1),
            (6, true) => 10_000,
            (_, true) => 20_000,
            (6, false) => 2_000_000,
            (_, false) => 4_000_000,
        })
    }

    /// Begins to measure, once it is awake.
    fn begin(&mut self, bench: &mut Bench, at: Time) {
        let at = at.max(self.copies);
        let ends = at + self.takes();
        self.measures = Some((at, ends));
        bench.wake_at(ends);
    }

    /// It is done: what it measured is there, and it rests, or goes on.
    pub fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.keep();
        if self.control & 3 == 3 {
            self.begin(bench, at + self.rests());
        } else {
            self.control &= !3;
            self.measures = None;
        }
    }

    /// Puts the air as it is in its registers, as finely as it was told to
    /// measure it.
    fn keep(&mut self) {
        let told = [self.control >> 5, self.control >> 2].map(|told| told & 7);
        // How much of what is new its filter takes.
        let share = match self.config >> 2 & 7 {
            n @ 0..=3 => 1.0 / f64::from(1_u8 << n),
            _ => 1.0 / 16.0,
        };
        let now = [self.air[0], self.air[1]].map(f64::from);
        let was = self.smooth.filter(|_| share < 1.0).unwrap_or(now);
        let smooth = [0, 1].map(|n| was[n] + (now[n] - was[n]) * share);
        self.smooth = Some(smooth);
        for (n, told) in told.into_iter().enumerate() {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let read = (smooth[n] + 0.5) as u32;
            self.measured[n] = match told {
                0 => SKIPPED,
                // Without its filter it has 16 bits, and one more for each
                // time it is told to look twice as often.
                1..=4 if share >= 1.0 => read & !((16 >> (told - 1)) - 1),
                _ => read,
            };
        }
        let is_skipped = self.damp == 0;
        self.measured[2] = if is_skipped {
            SKIPPED_DAMP
        } else {
            self.air[2]
        };
    }

    /// What it measured, as its registers have it.
    fn data(&self) -> [u8; 8] {
        let [warm, pressed, damp] = self.measured;
        let [_, p0, p1, p2] = (pressed << 4).to_be_bytes();
        let [_, t0, t1, t2] = (warm << 4).to_be_bytes();
        let [_, _, h0, h1] = damp.to_be_bytes();
        if self.is_damp {
            [p0, p1, p2, t0, t1, t2, h0, h1]
        } else {
            [p0, p1, p2, t0, t1, t2, 0, 0]
        }
    }

    /// One byte of the numbers the sums go by.
    fn own(&self, register: u8) -> u8 {
        let [h1, h2, h3, h4, h5, h6] = DAMP.map(i32::to_le_bytes);
        match register {
            CALIBRATION..=0x9f => {
                let n = usize::from(register - CALIBRATION);
                OWN[n / 2].to_le_bytes()[n % 2]
            }
            DAMP_FIRST if self.is_damp => h1[0],
            DAMP_REST..=0xe7 if self.is_damp => {
                // The fourth and the fifth have 12 bits, and share a byte.
                [
                    h2[0],
                    h2[1],
                    h3[0],
                    (h4[0] >> 4) | (h4[1] << 4),
                    (h4[0] & 0x0f) | (h5[0] << 4),
                    (h5[0] >> 4) | (h5[1] << 4),
                    h6[0],
                ][usize::from(register - DAMP_REST)]
            }
            _ => 0,
        }
    }

    fn status(&self, at: Time) -> u8 {
        let measures = self.measures.is_some_and(|(from, _)| at >= from);
        let copies = at < self.copies;
        (u8::from(measures) * MEASURES) | (u8::from(copies) * COPIES)
    }

    fn read(&self, at: Time, register: u8) -> u8 {
        match register {
            ID if self.is_damp => 0x60,
            ID => 0x58,
            CTRL_HUM if self.is_damp => self.damp_next,
            STATUS => self.status(at),
            CTRL_MEAS => self.control,
            CONFIG => self.config,
            DATA..=LAST => self.latched[usize::from(register - DATA)],
            _ => self.own(register),
        }
    }

    fn write(&mut self, bench: &mut Bench, at: Time, register: u8, byte: u8) {
        match register {
            RESET if byte == AGAIN => {
                self.restart(at);
                bench.sleep();
            }
            CTRL_HUM if self.is_damp => self.damp_next = byte & 7,
            CONFIG => self.config = byte & 0xfd,
            CTRL_MEAS => {
                (self.control, self.damp) = (byte, self.damp_next);
                // What it was doing is left undone.
                self.measures = None;
                bench.sleep();
                if byte & 3 != 0 {
                    self.begin(bench, at);
                }
            }
            _ => {}
        }
    }

    /// Somebody called it.
    pub fn called(&mut self, bench: &mut Bench, reads: bool) {
        self.latched = self.data();
        self.is_told = reads;
        if reads {
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    /// A byte for it: a register, then what goes in it, and another register
    /// after that. It is only as it is read that it goes on by itself.
    pub fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) {
        if self.is_told {
            self.write(bench, at, self.pointer, byte);
        } else {
            self.pointer = byte;
        }
        self.is_told = !self.is_told;
    }

    /// The next byte of it.
    pub fn give(&mut self, at: Time) -> u8 {
        let byte = self.read(at, self.pointer);
        self.pointer = self.pointer.wrapping_add(1);
        byte
    }

    /// Stops the run where it would talk another way, which is by SPI from the
    /// moment this leg of it is low.
    pub fn speaks(&self, bench: &mut Bench, chosen: Leg, ground: Leg) {
        if bench.volts(chosen) - bench.volts(ground) < 1.0 {
            bench.refuse("a pressure sensor whose CSB is low, which has it speak SPI");
        }
    }
}
