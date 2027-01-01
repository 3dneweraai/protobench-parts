//! The A4988 on its red board, the driver of a stepper motor with two coils: a
//! step of the motor for each rise of STEP, whole or in parts, with the current
//! its screw is set to.
//!
//! A motor of these is fed far more volts than its coils would stand, so that
//! their current comes fast, and the driver cuts them off and on again some
//! 30,000 times a second to keep the current where its screw says. Here the
//! driver puts on each coil the voltage that comes to on average: the current
//! is the same, and the whistle is not there.

use protobench_part::{Bench, Leg, Part, Span, Time, part};
use rotor::Taken;

/// Its inputs, by their place among its legs, down one side of the board.
/// Off while it is high. With nothing on it, it is low.
const ENABLE: usize = 0;
/// How small the steps are, this and the next two. With nothing on them, low,
/// they are whole.
const MS1: usize = 1;
/// Off, and back to where it starts, while it is low. The board leaves it to
/// its own.
const RESET: usize = 4;
/// Asleep while it is low. With nothing on it, it is high.
const SLEEP: usize = 5;
/// A step as it rises.
const STEP: usize = 6;
/// Which way.
const DIR: usize = 7;
/// Ground. The board joins it to the other one, beside VMOT.
const GND: Leg = Leg(8);
/// What feeds the motor, 8 to 35 V.
const VMOT: Leg = Leg(15);
/// Where each coil goes, from which to which its current is counted: 1A and
/// 1B, 2A and 2B.
const COILS: [[Leg; 2]; 2] = [[Leg(11), Leg(10)], [Leg(12), Leg(13)]];

/// The voltages it hears leave: across each coil, and that of the supply of the
/// motor.
const ACROSS: [usize; 2] = [0, 1];
const MOTOR: usize = 2;

/// What each of its switches keeps for itself, in ohms.
const SWITCH: f64 = 0.32;
/// The least the supply of the motor is, in volts.
const LEAST: f64 = 8.0;
/// The shortest STEP may be high, or low.
const PULSE: Span = Span::from_us(1);
/// From when it is woken to its first step.
const WAKES: Span = Span::from_ms(1);
/// Half way between its coils: where it starts.
const HOME: u8 = 8;
/// A coil that lets less through than this, in amperes, is not there.
const NOTHING: f64 = 1e-3;
/// What a coil has is near enough by less than this part of what it needs.
const OTHER: f64 = 1e-3;

/// The driver.
#[derive(Debug)]
pub struct A4988 {
    /// Whether its logic has power, and each of its inputs is high.
    is_fed: bool,
    high: [bool; 8],
    /// Where it is in the turn of the field, in sixteenths of a step, 64 of
    /// them.
    place: u8,
    /// When STEP last rose, or fell.
    edge: Time,
    /// Until when it is not awake enough to step.
    wakes: Time,
    /// What each coil seems to be, in ohms, and the voltage it was given.
    ohms: [f64; 2],
    given: [f64; 2],
    takes: Taken,
}

impl A4988 {
    fn out_of_its_box() -> Self {
        Self {
            is_fed: false,
            high: [false; 8],
            place: HOME,
            edge: Time::ZERO,
            wakes: Time::ZERO,
            ohms: [1.0; 2],
            given: [0.0; 2],
            takes: Taken::default(),
        }
    }

    /// What feeds the motor.
    fn motor(bench: &Bench) -> f64 {
        bench.volts(VMOT) - bench.volts(GND)
    }

    /// Whether its inputs ask it to hold the motor.
    fn is_asked(&self) -> bool {
        self.is_fed && !self.high[ENABLE] && self.high[RESET] && self.high[SLEEP]
    }

    /// Whether it holds the motor.
    fn is_on(&self, bench: &Bench) -> bool {
        self.is_asked() && Self::motor(bench) >= LEAST
    }

    /// How many sixteenths of a step it takes at a time.
    fn sixteenths(&self) -> u8 {
        match [self.high[MS1], self.high[MS1 + 1], self.high[MS1 + 2]] {
            [false, false, false] => 16,
            [true, false, false] => 8,
            [false, true, false] => 4,
            [true, true, false] => 2,
            // The others are not in its datasheet but for all three.
            _ => 1,
        }
    }

    /// The current it means to put in each coil, in amperes, while it is on.
    fn wants(&self, bench: &Bench) -> [f64; 2] {
        // What its screw is set to.
        let limit = bench.setting(0).max(0.0);
        let angle = f64::from(self.place) * std::f64::consts::PI / 32.0;
        [libm::cos(angle), libm::sin(angle)].map(|part| part * limit)
    }

    /// What it takes from the supply of the motor, in amperes, on average.
    fn amperes(&self, bench: &Bench) -> f64 {
        if !self.is_on(bench) {
            return 0.0;
        }
        let flows = self.flows(Self::across(bench));
        let watts = |(given, amperes): (f64, f64)| given * amperes;
        let watts = self.given.into_iter().zip(flows).map(watts);
        watts.sum::<f64>() / Self::motor(bench)
    }

    /// The voltage across each coil.
    fn across(bench: &Bench) -> [f64; 2] {
        COILS.map(|[a, b]| bench.volts(a) - bench.volts(b))
    }

    /// The current in each coil, by what is left of what it was given.
    fn flows(&self, across: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|n| (self.given[n] - across[n]) / (2.0 * SWITCH))
    }

    /// Its inputs, as its legs say.
    fn read(&mut self, bench: &Bench, at: Time) {
        let before = self.high;
        self.high = std::array::from_fn(|leg| self.is_fed && bench.is_high(Leg(leg)));
        if self.high[SLEEP] && !before[SLEEP] {
            self.wakes = at + WAKES;
        }
        if !self.high[RESET] || !self.high[SLEEP] {
            self.place = HOME;
        }
        if self.high[STEP] == before[STEP] {
            return;
        }
        // One that is too short, or comes while it cannot, is no step.
        let lasted = at - std::mem::replace(&mut self.edge, at);
        let hears = self.high[RESET] && self.high[SLEEP] && at >= self.wakes;
        if self.high[STEP] && hears && lasted >= PULSE {
            self.step();
        }
    }

    /// To the next place there is for steps of this size.
    fn step(&mut self) {
        let size = self.sixteenths();
        // Whole steps are between the coils, where both pull the same.
        let first = if size == 16 { HOME } else { 0 };
        let from = self.place + 64 - first;
        let to = if self.high[DIR] {
            (from / size + 1) * size
        } else {
            from.div_ceil(size) * size - size
        };
        self.place = (to + first) % 64;
    }

    /// Whether a coil that has so much is to have something else, when it needs
    /// so much.
    fn is_other(needs: f64, given: f64) -> bool {
        (needs - given).abs() > OTHER * needs.abs().max(1e-3)
    }

    /// From where to where the voltages on its coils and on its supply change
    /// nothing of what it does, when its coils need so much.
    fn minds(&self, bench: &mut Bench, across: [f64; 2], needs: [f64; 2]) {
        const ALL: f64 = f64::INFINITY;
        if !self.is_on(bench) {
            let most = if self.is_asked() {
                LEAST.next_down()
            } else {
                ALL
            };
            bench.leaves(ACROSS[0], -ALL, ALL);
            bench.leaves(ACROSS[1], -ALL, ALL);
            bench.leaves(MOTOR, -ALL, most);
            return;
        }
        let (mut least, mut most) = (LEAST, ALL);
        for n in [0, 1] {
            // By less than the bench itself is sure of.
            bench.leaves(ACROSS[n], across[n] - 1e-9, across[n] + 1e-9);
            // A supply that is lower than a coil needs is what it is given.
            let (needs, given) = (needs[n].abs(), self.given[n].abs());
            least = least.max(given / (1.0 + OTHER));
            if needs.is_infinite() || Self::is_other(needs, given) {
                most = most.min(given / (1.0 - OTHER));
            }
        }
        bench.leaves(MOTOR, least, most);
    }

    /// The voltage that takes each coil to its current, by what it seems to
    /// be, and what that makes of its four outputs.
    fn drive(&mut self, bench: &mut Bench) {
        if !self.is_on(bench) {
            self.given = [0.0; 2];
            for leg in COILS.into_iter().flatten() {
                bench.let_go(leg);
            }
            self.minds(bench, [0.0; 2], [0.0; 2]);
            return;
        }
        let most = Self::motor(bench);
        let across = Self::across(bench);
        let flows = self.flows(across);
        let mut needs = [0.0; 2];
        for (n, wants) in self.wants(bench).into_iter().enumerate() {
            let given = self.given[n];
            if given != 0.0 {
                self.ohms[n] = if flows[n].abs() < NOTHING {
                    f64::INFINITY
                } else {
                    (across[n] / flows[n]).max(0.0)
                };
            }
            needs[n] = if wants.abs() < NOTHING {
                0.0
            } else {
                wants * (self.ohms[n] + 2.0 * SWITCH)
            };
            let near = needs[n].clamp(-most, most);
            if Self::is_other(near, given) {
                self.given[n] = near;
            }
        }
        // With another voltage on a coil, what it is shows anew.
        self.minds(bench, across, needs);
        for ([a, b], given) in COILS.into_iter().zip(self.given) {
            bench.pull_above(a, GND, given.max(0.0), SWITCH);
            bench.pull_above(b, GND, (-given).max(0.0), SWITCH);
        }
    }
}

impl Part for A4988 {
    fn new(_: &mut Bench) -> Self {
        Self::out_of_its_box()
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.is_fed = is_fed;
        self.read(bench, at);
        bench.wake_at(at);
    }

    fn set(&mut self, bench: &mut Bench) {
        // Its screw turned: it looks at once.
        bench.wake_at(Time::ZERO);
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        self.read(bench, at);
        bench.wake_at(at);
    }

    fn wake(&mut self, bench: &mut Bench, _: Time) {
        // All its legs are where they go by now.
        self.drive(bench);
    }

    fn pass(&mut self, bench: &mut Bench, _: Span, volts: f64) {
        self.takes.tell(bench, self.amperes(bench), volts);
    }
}

part!(A4988);

/// Of what nobody sees from outside. The rest is in `behaviour`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_steps_are_as_small_as_it_is_told() {
        for (ms, parts) in [
            ([false, false, false], 1),
            ([true, false, false], 2),
            ([false, true, false], 4),
            ([true, true, false], 8),
            ([true, true, true], 16),
        ] {
            let mut driver = A4988::out_of_its_box();
            driver.high[MS1..][..3].copy_from_slice(&ms);
            assert_eq!(driver.sixteenths() * parts, 16);
        }
    }
}
