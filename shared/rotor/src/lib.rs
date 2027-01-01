//! A stepper motor: what its coils pull, and whether its rotor keeps up.
//!
//! The rotor is a magnet that turns to where the field of the coils points. A
//! step is the field pointing somewhere else. Nothing here counts steps to
//! decide where the motor is: the rotor has inertia, drag and friction, and
//! goes where they and the field take it. That is why one that is stepped too
//! fast stays behind and hums, why it reaches more speed when it is taken there
//! little by little, and why coils switched in the wrong order do not tell it
//! which way to go.
//!
//! There is nothing on its shaft: with a load it would fall behind sooner.

use std::f64::consts::FRAC_PI_2;

use protobench_part::{Bench, Span, Time};

/// How often a motor is looked at while it moves.
pub const LOOK: Span = Span::from_ms(1);

/// How a rotor answers its field, in steps of the motor and seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Make {
    /// How much a coil at its rated current speeds it up when it pulls square
    /// to it, in steps per second, each second.
    pub pull: f64,
    /// How much it is held back for each step per second it goes at: the
    /// voltage it makes as it turns, and the grease.
    pub drag: f64,
    /// What holds it back however slow it goes.
    pub friction: f64,
}

/// The rotor, between two fields: four steps take it around one turn of the
/// field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rotor {
    make: Make,
    /// Where it is, in steps from where it started, and how fast it goes.
    place: f64,
    speed: f64,
    /// The pull of the two pairs of coils, at right angles.
    field: [f64; 2],
    /// Until when it was followed.
    at: Time,
    /// Where the field points, if it does, in steps up to four.
    heading: Option<f64>,
    /// Where it would be had it followed every step.
    asked: f64,
    /// Since when that is only the nearest place the field points to.
    guessed: Option<Time>,
    /// Whether it is where nothing moves it.
    is_still: bool,
}

impl Rotor {
    /// The longest it is taken to be pulled the same way for.
    const PIECE: Span = Span::from_us(50);
    /// How long a program takes to put all its pins where it wants them.
    pub const SETTLES: Span = Span::from_ms(1);
    /// Steps in a turn of the field.
    const AROUND: f64 = 4.0;

    /// One at rest, with no field.
    #[must_use]
    pub fn new(make: Make) -> Self {
        Self {
            make,
            place: 0.0,
            speed: 0.0,
            field: [0.0; 2],
            at: Time::ZERO,
            heading: None,
            asked: 0.0,
            guessed: None,
            is_still: true,
        }
    }

    /// Where it is, in steps from where it started.
    #[must_use]
    pub fn place(&self) -> f64 {
        self.place
    }

    /// Whether it is where nothing moves it.
    #[must_use]
    pub fn is_still(&self) -> bool {
        self.is_still
    }

    /// Follows it until `to`.
    pub fn pass(&mut self, to: Time) {
        while !self.is_still && self.at < to {
            let next = (self.at + Self::PIECE).min(to);
            self.turn((next - self.at).as_secs_f64());
            self.at = next;
        }
        self.at = to;
    }

    fn turn(&mut self, seconds: f64) {
        let Make {
            pull,
            drag,
            friction,
        } = self.make;
        let (sin, cos) = libm::sincos(self.place * FRAC_PI_2);
        let [x, y] = self.field;
        let pulled = pull * (y * cos - x * sin);
        let speed = self.speed + (pulled - drag * self.speed) * seconds;
        // Friction stops it, and never sends it back.
        let held = friction * seconds;
        if speed.abs() > held {
            self.speed = speed - held.copysign(speed);
            self.place += self.speed * seconds;
        } else {
            self.speed = 0.0;
            self.is_still = pulled.abs() <= friction;
        }
    }

    /// The field changes, at `at`.
    pub fn feel(&mut self, at: Time, field: [f64; 2]) {
        self.pass(at);
        self.field = field;
        self.is_still = false;
        let [x, y] = field;
        if x == 0.0 && y == 0.0 {
            // It points nowhere: the last step it showed still counts.
            return;
        }
        let heading = libm::atan2(y, x) / FRAC_PI_2;
        let around = |steps: f64| steps - Self::AROUND * libm::round(steps / Self::AROUND);
        let step = self.heading.map(|before| around(heading - before));
        // From nowhere, or straight to the other side, it is not told which
        // way: the nearest is as good as any. Pins that go up one by one
        // point somewhere else on the way, so it guesses again until they are
        // all there.
        self.guessed = self.guessed.filter(|since| at - *since < Self::SETTLES);
        match step {
            Some(step) if self.guessed.is_none() && step.abs() < Self::AROUND / 2.0 - 1e-6 => {
                self.asked += step;
            }
            _ => {
                self.asked = self.place + around(heading - self.place);
                self.guessed.get_or_insert(at);
            }
        }
        self.heading = Some(heading);
    }

    /// How many steps it was told to take and did not, less than none when it
    /// was to go backwards. It loses them by the turn of the field, four at a
    /// time.
    #[must_use]
    pub fn lost(&self) -> f64 {
        // None is 0, and never -0.
        Self::AROUND * libm::round((self.asked - self.place) / Self::AROUND) + 0.0
    }
}

/// What a board with no coil on takes, in ohms.
const IDLE: f64 = 1e5;

/// What the first branch of a board resists, which takes so many amperes at so
/// many volts.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Taken {
    /// What it was last said to be, in ohms.
    ohms: f64,
}

impl Taken {
    /// Says it, when it is another.
    pub fn tell(&mut self, bench: &mut Bench, amperes: f64, volts: f64) {
        let ohms = if amperes > 0.0 { volts / amperes } else { IDLE };
        // Not for a hair of a change: each one solves the circuit.
        if ohms > 0.0 && (ohms - self.ohms).abs() > 0.02 * self.ohms {
            self.ohms = ohms;
            bench.resists(0, ohms);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both at once cost half of one after the other, and are the same bit by
    /// bit.
    #[test]
    fn a_sine_and_its_cosine_are_those_of_each() {
        let mut steps = -3_000.0;
        while steps < 3_000.0 {
            let angle = steps * FRAC_PI_2;
            let (sin, cos) = libm::sincos(angle);
            assert_eq!(sin.to_bits(), libm::sin(angle).to_bits(), "{angle}");
            assert_eq!(cos.to_bits(), libm::cos(angle).to_bits(), "{angle}");
            steps += 0.010_37;
        }
        for tiny in [0.0, 1e-300, 1e-12, 7e-9, 1.1e-8, 1.4e-8, 2e-8] {
            for angle in [tiny, -tiny] {
                let (sin, cos) = libm::sincos(angle);
                assert_eq!(sin.to_bits(), libm::sin(angle).to_bits(), "{angle}");
                assert_eq!(cos.to_bits(), libm::cos(angle).to_bits(), "{angle}");
            }
        }
    }
}
