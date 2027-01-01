//! A PCA9685 on the blue board of sixteen servos: sixteen outputs of pulses,
//! which go on by themselves once they are told.
//!
//! Each goes up at one point of a round of 4,096 and down at another, and all
//! of them by the same clock, a round at a time: 24 to 1,526 rounds a second.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

const GND: Leg = Leg(0);
const OE: Leg = Leg(1);
const VCC: Leg = Leg(4);
/// The first of the sixteen: the others follow.
const FIRST: usize = 6;
const OUTPUTS: usize = 16;
/// What an output is like, in ohms, with the 220 that the board puts before
/// each.
const GIVES: f64 = 250.0;

/// Its registers: two of what it does, its other addresses, four for each
/// output, four for all of them at once, and how slow its clock is.
const MODE1: u8 = 0;
const MODE2: u8 = 1;
const OTHERS: u8 = 2;
const OUTPUT: u8 = 6;
const ALL: u8 = 0xfa;
const SLOW: u8 = 0xfe;
/// In the first: to go on with what it did; a clock of somebody else; that the
/// register goes on by itself; and that it rests.
const AGAIN: u8 = 1 << 7;
const OUTER: u8 = 1 << 6;
const GOES_ON: u8 = 1 << 5;
const RESTS: u8 = 1 << 4;
/// In the second: all turned around, when it changes, and what is given: both
/// ways, or only low.
const TURNED: u8 = 1 << 4;
const AT_ONCE: u8 = 1 << 3;
const BOTH_WAYS: u8 = 1 << 2;
/// Of the 16 bits of where an output goes up, or down: that it always is.
const ALWAYS: u16 = 1 << 12;
const ROUND: u64 = 4_096;
/// A step of a round with the clock at its fastest: 40 ns.
const TICK: u64 = 40_000;

/// The chip.
#[derive(Debug)]
pub struct Pca9685 {
    modes: [u8; 2],
    others: [u8; 4],
    /// Where each output goes up and down, as it goes, and as it was told.
    goes: [[u16; 2]; OUTPUTS],
    told: [[u16; 2]; OUTPUTS],
    slow: u8,
    /// When the round that goes on began. None while it rests.
    began: Option<Time>,
    /// Which outputs are high.
    high: u16,
    register: u8,
    is_told: bool,
    asked: Asked,
}

impl Pca9685 {
    fn fresh() -> Self {
        Self {
            modes: [RESTS | 1, BOTH_WAYS],
            others: [0xe2, 0xe4, 0xe8, 0xe0],
            goes: [[0, ALWAYS]; OUTPUTS],
            told: [[0, ALWAYS]; OUTPUTS],
            slow: 30,
            began: None,
            high: 0,
            register: 0,
            is_told: false,
            asked: Asked::default(),
        }
    }

    /// A step of a round, in picoseconds.
    fn step(&self) -> u64 {
        TICK * (u64::from(self.slow) + 1)
    }

    /// Whether an output is high so far into a round, and where in the round
    /// it moves next.
    fn output(goes: [u16; 2], at: u64) -> (bool, u64) {
        let [up, down] = goes;
        if down & ALWAYS != 0 {
            return (false, ROUND);
        }
        if up & ALWAYS != 0 {
            return (true, ROUND);
        }
        let (up, down) = (u64::from(up & 0xfff), u64::from(down & 0xfff));
        // One that goes down before it goes up is high across the end.
        let is_high = if up <= down {
            (up..down).contains(&at)
        } else {
            !(down..up).contains(&at)
        };
        let next = [up, down].into_iter().filter(|point| *point > at).min();
        (is_high, next.unwrap_or(ROUND))
    }

    /// Puts each output where it is at this point of the round, and asks to be
    /// woken where the next of them moves.
    fn run(&mut self, bench: &mut Bench, at: Time) {
        let Some(began) = self.began else {
            self.high = 0;
            self.drive(bench);
            return bench.sleep();
        };
        let round = ROUND * self.step();
        let gone = at.as_ps() - began.as_ps();
        let began = Time::from_ps(at.as_ps() - gone % round);
        self.began = Some(began);
        // A wake that comes some picoseconds early is of the next step.
        let now = (gone % round) / self.step();
        let (mut high, mut next) = (0, ROUND);
        for (bit, goes) in self.goes.into_iter().enumerate() {
            let (is_high, moves) = Self::output(goes, now);
            high |= u16::from(is_high) << bit;
            next = next.min(moves);
        }
        // With nothing to move, there is nothing to wake for.
        let is_still = self.goes.iter().all(|[up, down]| (up | down) & ALWAYS != 0);
        if is_still {
            bench.sleep();
        } else {
            bench.wake_at(began + Span::from_ps(next * self.step()));
        }
        if high != self.high {
            let moved = high ^ self.high;
            self.high = high;
            self.move_(bench, moved);
        }
    }

    fn drive(&self, bench: &mut Bench) {
        self.move_(bench, 0xffff);
    }

    /// Gives what these outputs are at.
    fn move_(&self, bench: &mut Bench, which: u16) {
        let is_off = bench.is_high(OE);
        let [_, mode] = self.modes;
        for bit in (0..OUTPUTS).filter(|bit| which >> bit & 1 == 1) {
            let leg = Leg(FIRST + bit);
            let is_high = (self.high >> bit & 1 == 1) != (mode & TURNED != 0);
            match (is_off, mode & 3, mode & BOTH_WAYS != 0) {
                // Turned off by its leg it is low, or as it was told to be.
                (true, 1, true) => bench.pull(leg, VCC, GIVES),
                (true, 0, _) => bench.pull(leg, GND, GIVES),
                (true, ..) => bench.let_go(leg),
                (false, _, true) if is_high => bench.pull(leg, VCC, GIVES),
                (false, _, false) if is_high => bench.let_go(leg),
                _ => bench.pull(leg, GND, GIVES),
            }
        }
    }

    fn read(&self) -> u8 {
        match self.register {
            MODE1 | MODE2 => self.modes[usize::from(self.register)],
            OTHERS..OUTPUT => self.others[usize::from(self.register - OTHERS)],
            OUTPUT..=0x45 => {
                let at = usize::from(self.register - OUTPUT);
                self.told[at / 4][at / 2 % 2].to_le_bytes()[at % 2]
            }
            SLOW => self.slow,
            _ => 0,
        }
    }

    fn write(&mut self, bench: &mut Bench, at: Time, byte: u8) {
        match self.register {
            MODE1 => self.mode(bench, at, byte),
            MODE2 => {
                self.modes[1] = byte & 0x1f;
                self.drive(bench);
            }
            OTHERS..OUTPUT => self.others[usize::from(self.register - OTHERS)] = byte & 0xfe,
            OUTPUT..=0x45 => {
                let at = usize::from(self.register - OUTPUT);
                put(&mut self.told[at / 4], at % 4, byte);
            }
            ALL..SLOW => {
                let at = usize::from(self.register - ALL);
                self.told.iter_mut().for_each(|one| put(one, at, byte));
            }
            // Its clock is set only while it rests.
            SLOW if self.modes[0] & RESTS != 0 => self.slow = byte.max(3),
            _ => {}
        }
        if self.modes[1] & AT_ONCE != 0 {
            self.apply(bench, at);
        }
    }

    fn mode(&mut self, bench: &mut Bench, at: Time, byte: u8) {
        if byte & OUTER != 0 {
            return bench.refuse("a PCA9685 by a clock that comes from outside");
        }
        let was = self.modes[0];
        // That it has something to go on with is written to be cleared.
        let waits = was & AGAIN & !byte;
        let ran = self.began.is_some();
        self.modes[0] = byte & 0x3f | waits;
        if byte & RESTS != 0 {
            let is_cut = ran && self.goes.iter().any(|[up, down]| (up | down) & ALWAYS == 0);
            self.modes[0] |= if is_cut { AGAIN } else { 0 };
            self.began = None;
        } else if !ran {
            self.began = Some(at);
        }
        self.run(bench, at);
    }

    /// What it was told of its outputs counts from here on.
    fn apply(&mut self, bench: &mut Bench, at: Time) {
        if self.goes != self.told {
            self.goes = self.told;
            self.run(bench, at);
        }
    }
}

/// One of the four bytes of an output: where it goes up, low and high, and
/// where it goes down.
fn put(output: &mut [u16; 2], at: usize, byte: u8) {
    let mut word = output[at / 2].to_le_bytes();
    word[at % 2] = if at % 2 == 1 { byte & 0x1f } else { byte };
    output[at / 2] = u16::from_le_bytes(word);
}

impl Part for Pca9685 {
    fn new(_: &mut Bench) -> Self {
        Self::fresh()
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, _: bool) {
        let asked = std::mem::take(&mut self.asked);
        *self = Self {
            asked,
            ..Self::fresh()
        };
        bench.sleep();
        self.drive(bench);
    }

    fn heard(&mut self, bench: &mut Bench, _: Time, _: u64) {
        self.drive(bench);
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        self.is_told = false;
        // Whoever sets it asks it nothing, and is heard as well.
        let _ = reads;
        self.asked.answered = self.asked.answered.saturating_add(1);
        bench.show(&self.asked);
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        if !std::mem::replace(&mut self.is_told, true) {
            self.register = byte;
            return true;
        }
        self.write(bench, at, byte);
        self.go_on();
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        let byte = self.read();
        self.go_on();
        byte
    }

    fn released(&mut self, bench: &mut Bench, at: Time) {
        self.apply(bench, at);
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.run(bench, at);
    }
}

impl Pca9685 {
    fn go_on(&mut self) {
        if self.modes[0] & GOES_ON != 0 {
            // After the last of the outputs it is back at the first register.
            self.register = match self.register {
                0x45 => 0,
                at => at.wrapping_add(1),
            };
        }
    }
}

part!(Pca9685);
