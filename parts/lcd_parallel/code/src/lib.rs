//! A display of two lines of sixteen characters as it comes, with the sixteen
//! pins of its chip, an HD44780, and nothing on its back.
//!
//! Each of its lines is high above 2.2 V and low below 0.6 V, as its datasheet
//! has it. RS, RW and the data bus are pulled up inside, so one that is left
//! alone is high: with RW not taken to GND the display is always read and
//! never written to, and shows nothing.
//!
//! The dots turn dark by the voltage from VCC to V0, which the potentiometer
//! of every circuit with one sets. Here they are seen from 3.5 V up, and not at
//! all below that: on a real one they fade in, and with V0 at GND the places
//! that are empty darken too.

use hd44780::Hd44780;
use protobench_part::{Bench, Leg, Part, Time, part};

const VCC: Leg = Leg(1);
const V0: Leg = Leg(2);
const RS: Leg = Leg(3);
const RW: Leg = Leg(4);
const E: Leg = Leg(5);
const VSS: Leg = Leg(0);
/// D0 to D7.
const BUS: [Leg; 8] = [
    Leg(6),
    Leg(7),
    Leg(8),
    Leg(9),
    Leg(10),
    Leg(11),
    Leg(12),
    Leg(13),
];

/// How hard it drives its data bus, in ohms: 0.205 mA from 2.4 V up, and
/// 1.2 mA with 0.4 V left.
const UP: f64 = 12_700.0;
const DOWN: f64 = 330.0;
/// What the light behind it has across it when it shines, in volts.
const SHINES: f64 = 2.5;
/// Fed before this, 1 ms, it was turned on with its board. The chip
/// of an Uno, a Nano or a Mega runs nothing for 65 ms from when its power comes,
/// by its fuses, and the time of the bench begins at the first thing it runs: by
/// then the display has started. Its usual library counts on it, and writes at
/// 1 ms.
const WITH_THE_BOARD: Time = Time::from_ps(1_000_000_000);

/// The display.
#[derive(Debug)]
pub struct Lcd {
    display: Hd44780,
    /// Whether E was high.
    was_up: bool,
    /// What it drives its data bus with while it is read.
    gives: Option<u8>,
    is_lit: bool,
}

impl Lcd {
    /// What is on its data bus.
    fn bus(bench: &Bench) -> u8 {
        let high = |(n, leg): (usize, Leg)| u8::from(bench.is_high(leg)) << n;
        BUS.into_iter().enumerate().map(high).sum()
    }

    /// Drives the data bus with what it is read, or lets go of it.
    fn drive(&mut self, bench: &mut Bench, gives: Option<u8>) {
        if gives == std::mem::replace(&mut self.gives, gives) {
            return;
        }
        for (n, leg) in BUS.into_iter().enumerate() {
            match gives {
                // By halves, the lower lines are nobody's.
                Some(_) if n < 4 && self.display.by_halves() => {}
                Some(byte) if byte >> n & 1 == 1 => bench.pull(leg, VCC, UP),
                Some(_) => bench.pull(leg, VSS, DOWN),
                None => bench.let_go(leg),
            }
        }
    }
}

impl Part for Lcd {
    fn new(_: &mut Bench) -> Self {
        Self {
            display: Hd44780::off(),
            was_up: false,
            gives: None,
            is_lit: false,
        }
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.display = match is_fed {
            true if at < WITH_THE_BOARD => Hd44780::started(at),
            true => Hd44780::fed(at),
            false => Hd44780::off(),
        };
        // A pulse of E is one that rose with the display on: until a program
        // drives it, where it was before is nobody's word.
        (self.was_up, self.gives) = (false, None);
        self.display.is_seen(!bench.is_high(V0));
        self.display.show(bench, at, self.is_lit);
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        self.display.is_seen(!bench.is_high(V0));
        let (is_up, is_data) = (bench.is_high(E), bench.is_high(RS));
        let was_up = std::mem::replace(&mut self.was_up, is_up);
        if bench.is_high(RW) {
            if was_up && !is_up {
                self.display.was_read(at, is_data);
            }
            let gives = is_up.then(|| self.display.answer(at, is_data));
            self.drive(bench, gives);
        } else {
            self.drive(bench, None);
            if was_up
                && !is_up
                && let Err(why) = self.display.write(at, Self::bus(bench), is_data)
            {
                bench.refuse(&why);
            }
        }
        self.display.show(bench, at, self.is_lit);
    }

    fn stepped(&mut self, bench: &mut Bench, at: Time, volts: f64) {
        self.is_lit = volts > SHINES;
        self.display.show(bench, at, self.is_lit);
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.display.turn();
        self.display.show(bench, at, self.is_lit);
    }
}

part!(Lcd);
