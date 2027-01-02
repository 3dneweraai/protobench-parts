//! A PCF8574, the chip alone with its 16 legs: eight more pins, on two wires.
//!
//! Each pin is pulled low hard, or up very softly, by a tenth of a
//! milliampere, and there is nothing else to set: one that is up is also one
//! that is read. So an LED goes between the supply and a pin, and not between
//! a pin and the ground.

use protobench_part::{Asked, Bench, Leg, Part, Time, part};

/// The eight, P0 first.
const PINS: [Leg; 8] = [
    Leg(3),
    Leg(4),
    Leg(5),
    Leg(6),
    Leg(8),
    Leg(9),
    Leg(10),
    Leg(11),
];
const GND: Leg = Leg(7);
const INT: Leg = Leg(12);
const VCC: Leg = Leg(15);
/// What a pin is to the ground while it is low, in ohms, and to the supply
/// while it is not.
const LOW: f64 = 40.0;
const SOFT: f64 = 47_000.0;

/// The chip.
#[derive(Debug, Default)]
pub struct Pcf8574 {
    /// What it was told: a bit for each pin.
    told: u8,
    /// How the pins were when somebody last read or wrote it, by which INT
    /// tells that one of them moved.
    seen: u8,
    asked: Asked,
}

fn pins(bench: &Bench) -> u8 {
    let bits = PINS.iter().enumerate();
    bits.fold(0, |all, (bit, leg)| {
        all | u8::from(bench.is_high(*leg)) << bit
    })
}

impl Pcf8574 {
    fn drive(&self, bench: &mut Bench) {
        for (bit, leg) in PINS.into_iter().enumerate() {
            if self.told >> bit & 1 == 1 {
                bench.pull(leg, VCC, SOFT);
            } else {
                bench.pull(leg, GND, LOW);
            }
        }
    }

    /// Tells whether one of those that are read is not as it was seen.
    fn ring(&self, bench: &mut Bench) {
        if (pins(bench) ^ self.seen) & self.told == 0 {
            bench.let_go(INT);
        } else {
            bench.pull(INT, GND, LOW);
        }
    }
}

impl Part for Pcf8574 {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, is_fed: bool) {
        // All of them up, as it wakes.
        (self.told, self.seen) = (0xff, 0xff);
        if is_fed {
            self.drive(bench);
        } else {
            for leg in PINS {
                bench.let_go(leg);
            }
        }
        bench.let_go(INT);
    }

    fn heard(&mut self, bench: &mut Bench, _: Time) {
        self.ring(bench);
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        if reads {
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    fn take(&mut self, bench: &mut Bench, _: Time, byte: u8) -> bool {
        // To be written quiets it, and one that goes up is taken to get there:
        // it has not yet, and that is no move of it.
        self.seen = pins(bench) | byte & !self.told;
        self.told = byte;
        self.drive(bench);
        bench.let_go(INT);
        true
    }

    fn give(&mut self, bench: &mut Bench, _: Time) -> u8 {
        self.seen = pins(bench);
        self.ring(bench);
        self.seen
    }
}

part!(Pcf8574);
