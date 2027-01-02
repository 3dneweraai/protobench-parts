//! An HMC5883L on the blue board GY-273: the field of the Earth on three axes,
//! from which a sketch finds the north.
//!
//! It gives Z between X and Y. It measures without an error, and needs no
//! calibration, which a real one always does.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

const VCC: Leg = Leg(0);
const GND: Leg = Leg(1);
const READY_LEG: Leg = Leg(4);
/// What that one is softly held at inside, by the regulator of the board, and
/// by how many ohms.
const LOGIC: f64 = 3.3;
const SOFT: f64 = 47_000.0;

/// Its registers: how fast, how much, how it measures, six of data, how it is,
/// and three that say who it is.
const FAST: u8 = 0;
const GAIN: u8 = 1;
const MODE: u8 = 2;
const DATA: u8 = 3;
const STATUS: u8 = 9;
const WHO: u8 = 10;
const LAST: u8 = 12;
/// How it is: something new to read, and data that is held while it is read.
const READY: u8 = 1;
const HELD: u8 = 2;
/// What it says of what does not fit.
const TOO_MUCH: i16 = -4_096;
/// Steps in a gauss for each of its gains, and milliseconds from one measure to
/// the next for each of its speeds.
const STEPS: [f64; 8] = [1_370.0, 1_090.0, 820.0, 660.0, 440.0, 390.0, 330.0, 230.0];
const EVERY: [u64; 7] = [1_333_333, 666_667, 333_333, 133_333, 66_667, 33_333, 13_333];
/// How long one that is asked for alone takes, in microseconds.
const ALONE: u64 = 6_000;
/// How long its leg is low for after each.
const LOW: Span = Span::from_us(250);

/// Its leg with nothing to tell: held up by the chip itself.
fn rest(bench: &mut Bench) {
    let supply = bench.volts(VCC) - bench.volts(GND);
    bench.pull_above(READY_LEG, GND, supply.clamp(0.0, LOGIC), SOFT);
}

/// The compass.
#[derive(Debug)]
pub struct Hmc5883l {
    /// The three that are written.
    told: [u8; 3],
    status: u8,
    /// In the order they are read: X, Z and Y.
    axes: [i16; 3],
    /// Which of the six bytes of a measure were read.
    read: u8,
    pointer: u8,
    is_told: bool,
    /// When it measured last, while its leg is still low for it.
    rang: Option<Time>,
    asked: Asked,
}

impl Hmc5883l {
    fn fresh() -> Self {
        Self {
            told: [0x10, 0x20, 0x01],
            status: 0,
            axes: [0; 3],
            read: 0,
            pointer: 0,
            is_told: false,
            rang: None,
            asked: Asked::default(),
        }
    }

    fn begin(&mut self, bench: &mut Bench, at: Time) {
        self.rang = None;
        rest(bench);
        let us = match self.told[usize::from(MODE)] & 3 {
            0 => EVERY.get(usize::from(self.told[0] >> 2 & 7)).copied(),
            1 => Some(ALONE),
            _ => None,
        };
        match us {
            Some(us) => bench.wake_at(at + Span::from_us(us)),
            None => bench.sleep(),
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    fn measure(&mut self, bench: &Bench) {
        // While it is being read it stays as it is.
        if self.status & HELD != 0 {
            return;
        }
        let held = [0, 1, 2].map(|setting| bench.setting(setting));
        let [x, y, z] = compass::field(held[0], held[1], held[2]);
        // With a field of its own, to be tried by.
        let own = match self.told[usize::from(FAST)] & 3 {
            1 => 1.0,
            2 => -1.0,
            _ => 0.0,
        };
        let steps = STEPS[usize::from(self.told[usize::from(GAIN)] >> 5)];
        self.axes = [x + 1.16 * own, z + 1.08 * own, y + 1.16 * own].map(|gauss| {
            let count = (gauss * steps).round();
            if count.abs() > 2_047.0 {
                TOO_MUCH
            } else {
                count as i16
            }
        });
        self.read = 0;
        self.status = READY;
    }

    fn give_one(&mut self) -> u8 {
        match self.pointer {
            at @ FAST..DATA => self.told[usize::from(at)],
            at @ DATA..STATUS => {
                let place = at - DATA;
                self.read |= 1 << place;
                // With all six read, there is nothing new.
                self.status = if self.read == 0x3f { 0 } else { READY | HELD };
                self.axes[usize::from(place / 2)].to_be_bytes()[usize::from(place % 2)]
            }
            STATUS => self.status,
            at @ WHO..=LAST => b"H43"[usize::from(at - WHO)],
            _ => 0,
        }
    }

    fn next(&mut self) {
        self.pointer = match self.pointer {
            // After the last of the data it is back at the first.
            8 => DATA,
            LAST.. => 0,
            at => at + 1,
        };
    }
}

impl Part for Hmc5883l {
    fn new(_: &mut Bench) -> Self {
        Self::fresh()
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        let asked = std::mem::take(&mut self.asked);
        *self = Self {
            asked,
            ..Self::fresh()
        };
        if is_fed {
            // It measures once by itself as it wakes.
            self.begin(bench, at);
        } else {
            bench.let_go(READY_LEG);
            bench.sleep();
        }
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
            self.pointer = byte;
            return true;
        }
        if let Some(told) = self.told.get_mut(usize::from(self.pointer)) {
            *told = byte;
            if self.pointer == MODE {
                // Told how to measure, it lets go of what it was being read.
                self.status = 0;
                self.begin(bench, at);
            }
        }
        self.next();
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        let byte = self.give_one();
        self.next();
        byte
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        if let Some(rang) = self.rang {
            // One that was asked for alone is not followed by another.
            if matches!(self.told[usize::from(MODE)] & 3, 0) {
                return self.begin(bench, rang);
            }
            self.rang = None;
            rest(bench);
            return bench.sleep();
        }
        self.measure(bench);
        self.rang = Some(at);
        bench.pull(READY_LEG, GND, 40.0);
        bench.wake_at(at + LOW);
    }
}

part!(Hmc5883l);
