//! A QMC5883L on the blue board GY-271: the field of the Earth on three axes,
//! from which a sketch finds the north.
//!
//! It is the chip that comes on nearly every board sold as an HMC5883L, and it
//! is another one: another address, other registers. It measures without an
//! error, and needs no calibration, which a real one always does.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

const VCC: Leg = Leg(0);
const GND: Leg = Leg(1);
const READY_LEG: Leg = Leg(4);
/// What that one is at when it is high, by the regulator of the board, and how
/// hard it holds, in ohms.
const LOGIC: f64 = 3.3;
const OUTPUT: f64 = 40.0;

/// Its registers: six of data, how it is, two of how warm it is, and how it
/// works.
const STATUS: u8 = 6;
const HEAT: u8 = 7;
const CONTROL: u8 = 9;
const SECOND: u8 = 10;
const PERIOD: u8 = 11;
const WHO: u8 = 13;
/// How it is: something new to read, more than fits, and one that nobody read.
const READY: u8 = 1;
const OVERFLOWS: u8 = 2;
const SKIPPED: u8 = 4;
/// In the second of how it works: to begin again, to go round the data, and to
/// keep its leg still.
const AGAIN: u8 = 1 << 7;
const ROLLS: u8 = 1 << 6;
const IS_MUTE: u8 = 1;

/// The compass.
#[derive(Debug)]
pub struct Qmc5883l {
    control: u8,
    second: u8,
    period: u8,
    status: u8,
    axes: [i16; 3],
    pointer: u8,
    is_told: bool,
    asked: Asked,
}

impl Qmc5883l {
    fn fresh() -> Self {
        Self {
            control: 0,
            second: 0,
            period: 0,
            status: 0,
            axes: [0; 3],
            pointer: 0,
            is_told: false,
            asked: Asked::default(),
        }
    }

    /// How long one measure takes, if it measures.
    fn every(&self) -> Option<Span> {
        let hertz = [10, 50, 100, 200][usize::from(self.control >> 2 & 3)];
        (self.control & 3 == 1).then(|| Span::from_us(1_000_000 / hertz))
    }

    fn begin(&mut self, bench: &mut Bench, at: Time) {
        match self.every() {
            Some(every) => bench.wake_at(at + every),
            None => bench.sleep(),
        }
    }

    /// Its leg is high while there is something to read.
    fn ring(&self, bench: &mut Bench) {
        if self.status & READY != 0 && self.second & IS_MUTE == 0 {
            let supply = bench.volts(VCC) - bench.volts(GND);
            bench.pull_above(READY_LEG, GND, supply.clamp(0.0, LOGIC), OUTPUT);
        } else {
            bench.pull(READY_LEG, GND, OUTPUT);
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    fn measure(&mut self, bench: &Bench) {
        // Up to 2 gauss, or up to 8.
        let scale = match self.control >> 4 & 3 {
            0 => 12_000.0,
            _ => 3_000.0,
        };
        let held = [0, 1, 2].map(|setting| bench.setting(setting));
        let counts = compass::field(held[0], held[1], held[2]).map(|gauss| (gauss * scale).round());
        let fits = counts.iter().all(|count| count.abs() <= 32_767.0);
        // As wide as it goes, past that.
        self.axes = counts.map(|count| count as i16);
        let skipped = if self.status & READY == 0 { 0 } else { SKIPPED };
        self.status = READY | skipped | if fits { 0 } else { OVERFLOWS };
    }

    fn read(&mut self, bench: &mut Bench) -> u8 {
        match self.pointer {
            at @ 0..STATUS => {
                // Any of the six, read, is the measure read.
                self.status &= !(READY | SKIPPED);
                self.ring(bench);
                self.axes[usize::from(at / 2)].to_le_bytes()[usize::from(at % 2)]
            }
            STATUS => self.status,
            // It is not told from what: only how it changes counts.
            HEAT | 8 => 0,
            CONTROL => self.control,
            SECOND => self.second,
            PERIOD => self.period,
            WHO => 0xff,
            _ => 0,
        }
    }

    fn write(&mut self, bench: &mut Bench, at: Time, byte: u8) {
        match self.pointer {
            CONTROL => {
                let was = std::mem::replace(&mut self.control, byte);
                if was != byte {
                    self.begin(bench, at);
                }
            }
            SECOND if byte & AGAIN != 0 => {
                let asked = std::mem::take(&mut self.asked);
                *self = Self {
                    asked,
                    pointer: SECOND,
                    is_told: true,
                    ..Self::fresh()
                };
                self.begin(bench, at);
                self.ring(bench);
            }
            SECOND => {
                self.second = byte & (ROLLS | IS_MUTE);
                self.ring(bench);
            }
            PERIOD => self.period = byte,
            _ => {}
        }
    }

    fn next(&mut self) {
        self.pointer = match self.pointer {
            STATUS if self.second & ROLLS != 0 => 0,
            at => at.wrapping_add(1) & 0x7f,
        };
    }
}

impl Part for Qmc5883l {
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
        if std::mem::replace(&mut self.is_told, true) {
            self.write(bench, at, byte);
            self.next();
        } else {
            self.pointer = byte & 0x7f;
        }
        true
    }

    fn give(&mut self, bench: &mut Bench, _: Time) -> u8 {
        let byte = self.read(bench);
        self.next();
        byte
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.measure(bench);
        self.ring(bench);
        self.begin(bench, at);
    }
}

part!(Qmc5883l);
