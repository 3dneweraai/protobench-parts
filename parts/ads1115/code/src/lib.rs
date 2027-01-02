//! An ADS1115 on its small blue board: four inputs that read a voltage in 16
//! bits, one at a time, or how far one is from another.
//!
//! It measures once when it is told to, or over and over. It reads its inputs
//! as they are when a measure ends, and without an error: a real one takes
//! what they were on average while it measured.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

const ALRT: Leg = Leg(4);
const GND: Leg = Leg(8);
/// The four inputs, A0 first.
const INPUTS: [Leg; 4] = [Leg(3), Leg(2), Leg(1), Leg(0)];
/// What the transistor of ALRT is to the ground while it is on, in ohms.
const LOW: f64 = 50.0;

/// Its registers, and what the second is as it starts.
const MEASURED: u8 = 0;
const CONFIG: u8 = 1;
const FLOOR: u8 = 2;
const FRESH: u16 = 0x8583;
/// In the second: to measure now, or that it does not; that it measures once;
/// that ALRT goes by both limits; that it is high that tells; and that it
/// tells until somebody reads.
const NOW: u16 = 1 << 15;
const ONCE: u16 = 1 << 8;
const WINDOW: u16 = 1 << 4;
const HIGH: u16 = 1 << 3;
const LATCHES: u16 = 1 << 2;
/// How long it takes to wake before it measures once.
const WAKES: Span = Span::from_us(25);
/// How long ALRT tells that a measure is there, when it goes on by itself.
const PULSE: Span = Span::from_us(8);

/// The converter.
#[derive(Debug)]
pub struct Ads1115 {
    config: u16,
    measured: i16,
    /// Below and above these ALRT tells.
    limits: [i16; 2],
    /// How many measures in a row were past a limit.
    past: u8,
    /// Whether ALRT tells.
    tells: bool,
    /// When the measure that goes on is done.
    done: Option<Time>,
    /// The register that is read and written, and which byte of it is next.
    register: u8,
    place: usize,
    is_told: bool,
    high: u8,
    says: [u8; 2],
    asked: Asked,
}

impl Ads1115 {
    fn fresh() -> Self {
        Self {
            config: FRESH,
            measured: 0,
            limits: [i16::MIN, i16::MAX],
            past: 0,
            tells: false,
            done: None,
            register: MEASURED,
            place: 0,
            is_told: false,
            high: 0,
            says: [0; 2],
            asked: Asked::default(),
        }
    }

    /// How many volts the most it says stands for.
    fn reach(&self) -> f64 {
        [6.144, 4.096, 2.048, 1.024, 0.512, 0.256, 0.256, 0.256][usize::from(self.config >> 9 & 7)]
    }

    /// How long a measure takes.
    fn takes(&self) -> Span {
        let a_second = [8, 16, 32, 64, 128, 250, 475, 860][usize::from(self.config >> 5 & 7)];
        Span::from_ps(1_000_000_000_000 / a_second)
    }

    /// Whether ALRT tells that a measure is there, and not of its limits.
    fn is_bell(&self) -> bool {
        self.limits[1] < 0 && self.limits[0] >= 0
    }

    fn measures(&mut self, bench: &mut Bench, from: Time) {
        let done = from + self.takes();
        self.done = Some(done);
        bench.wake_at(done);
    }

    #[allow(clippy::cast_possible_truncation)]
    fn read(&self, bench: &Bench) -> i16 {
        let volts = |input: usize| bench.volts(INPUTS[input]);
        let across = match self.config >> 12 & 7 {
            0 => volts(0) - volts(1),
            1 => volts(0) - volts(3),
            2 => volts(1) - volts(3),
            3 => volts(2) - volts(3),
            input => volts(usize::from(input) - 4),
        };
        // It goes no further than its own ends, and neither does this.
        (across / self.reach() * 32_768.0).round() as i16
    }

    /// Whether it is time for ALRT to tell, with what it measured.
    fn judge(&mut self) {
        let [floor, ceiling] = self.limits;
        let is_window = self.config & WINDOW != 0;
        let is_past = self.measured > ceiling || is_window && self.measured < floor;
        self.past = if is_past {
            self.past.saturating_add(1)
        } else {
            0
        };
        let needed = match self.config & 3 {
            0 => 1,
            1 => 2,
            2 => 4,
            _ => return self.tells = false,
        };
        if self.past >= needed {
            self.tells = true;
        } else if self.config & LATCHES == 0 {
            // Cool enough: below the floor, or back between the two.
            let is_over = if is_window {
                !is_past
            } else {
                self.measured < floor
            };
            self.tells &= !is_over;
        }
    }

    fn drive(&self, bench: &mut Bench) {
        if self.tells == (self.config & HIGH == 0) {
            bench.pull(ALRT, GND, LOW);
        } else {
            bench.let_go(ALRT);
        }
    }

    fn content(&self) -> u16 {
        match self.register {
            MEASURED => self.measured.cast_unsigned(),
            CONFIG => self.config & !NOW | if self.done.is_none() { NOW } else { 0 },
            register => self.limits[usize::from(register - FLOOR)].cast_unsigned(),
        }
    }

    fn write(&mut self, bench: &mut Bench, at: Time, word: u16) {
        match self.register {
            MEASURED => {}
            CONFIG => {
                self.config = word & !NOW;
                if word & 3 == 3 {
                    (self.past, self.tells) = (0, false);
                }
                if word & ONCE == 0 {
                    self.measures(bench, at);
                } else if word & NOW != 0 {
                    self.tells &= !self.is_bell();
                    self.measures(bench, at + WAKES);
                }
            }
            register => self.limits[usize::from(register - FLOOR)] = word.cast_signed(),
        }
        self.drive(bench);
    }
}

impl Part for Ads1115 {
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
        bench.let_go(ALRT);
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        (self.is_told, self.place) = (false, 0);
        if reads {
            self.says = self.content().to_be_bytes();
            if self.register == MEASURED && self.config & LATCHES != 0 && !self.is_bell() {
                self.tells = false;
                self.drive(bench);
            }
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        if !std::mem::replace(&mut self.is_told, true) {
            self.register = byte & 3;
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
        let Some(done) = self.done else {
            return;
        };
        if at < done {
            // The end of a pulse.
            self.tells = false;
            bench.wake_at(done);
            return self.drive(bench);
        }
        self.measured = self.read(bench);
        let goes_on = self.config & ONCE == 0;
        if goes_on {
            self.measures(bench, at);
        } else {
            self.done = None;
        }
        if !self.is_bell() {
            self.judge();
        } else if self.config & 3 != 3 {
            self.tells = true;
            if goes_on {
                bench.wake_at(at + PULSE);
            }
        }
        self.drive(bench);
    }
}

part!(Ads1115);
