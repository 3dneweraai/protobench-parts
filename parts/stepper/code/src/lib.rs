//! The little geared motor of every kit, a 28BYJ-48 of 5 V, with the board it
//! is sold with: a ULN2003, whose four switches each pull a coil to ground
//! while its input is high.
//!
//! The five wires of the motor are plugged into the board, so the legs are
//! those of the board.
//!
//! The makers of the motor promise that it starts at 600 half steps a second.
//! This one starts at up to some 1,100, which is 550 whole ones, and taken
//! there little by little it goes on at some 1,000 whole ones: what is usual on
//! a table, with nothing on its shaft.

use protobench_part::{Bench, Leg, Part, Span, Steps, Time, part};
use rotor::{LOOK, Make, Rotor, Taken};

/// The input of each coil, in the order they are printed.
const IN: [Leg; 4] = [Leg(0), Leg(1), Leg(2), Leg(3)];
/// Ground, printed as a minus.
const GND: Leg = Leg(4);
/// What feeds the coils, printed as a plus: 5 V for this motor.
const VCC: Leg = Leg(5);

/// Whole steps in a turn of the motor, before the gears.
const STEPS: f64 = 32.0;
/// Turns of the motor in one of the shaft: 32/9 × 22/11 × 26/9 × 31/10.
/// Not 64, which is what is printed on it.
const GEARS: f64 = 25_792.0 / 405.0;

const MAKE: Make = Make {
    pull: 220_000.0,
    drag: 228.0,
    friction: 44_000.0,
};

/// What a coil is, in ohms.
const COIL: f64 = 50.0;
/// What a switch of the ULN2003 keeps for itself.
const SWITCH: f64 = 1.0;
/// What the light of each coil on the board takes, for each volt.
const LIGHT: f64 = 0.6e-3;
/// For how long after it that two coils fought is told.
const TOLD: Span = Span::from_ms(1_000);

/// The motor and its four switches.
#[derive(Debug)]
struct Motor {
    rotor: Rotor,
    /// Which coils are on, and the supply they were last felt with.
    coils: [bool; 4],
    fed: f64,
    /// When it is looked at next, while it moves.
    look: Option<Time>,
    /// Since when two coils pull against each other.
    fights: Option<Time>,
    /// Whether they have for longer than a program takes from one pin to the
    /// next, and until when that is still told.
    is_clash: bool,
    clashes: Option<Time>,
}

impl Motor {
    fn new() -> Self {
        Self {
            rotor: Rotor::new(MAKE),
            coils: [false; 4],
            fed: 0.0,
            look: None,
            fights: None,
            is_clash: false,
            clashes: None,
        }
    }

    /// How far the shaft turned since it was made, in degrees. More is
    /// clockwise, looking at the shaft, which is where the coils on in the
    /// order they are printed take it.
    fn degrees(&self) -> f64 {
        self.rotor.place() / (STEPS * GEARS) * 360.0
    }

    /// What it takes from its supply now, in amperes.
    fn amperes(&self) -> f64 {
        let coil = self.current() + self.fed.max(0.0) * LIGHT;
        self.coils.iter().filter(|on| **on).map(|_| coil).sum()
    }

    /// Of a coil that is on.
    fn current(&self) -> f64 {
        (self.fed - SWITCH).max(0.0) / COIL
    }

    /// Whether two coils that undo each other were on together of late.
    fn is_clashing(&self) -> bool {
        self.is_clash || self.clashes.is_some()
    }

    /// Its coils go on and off, or its supply moves.
    fn read(&mut self, at: Time, coils: [bool; 4], fed: f64) {
        // Not for a hair of a change of the supply, which others move too.
        if coils == self.coils && (fed - self.fed).abs() < 0.05 {
            return;
        }
        (self.coils, self.fed) = (coils, fed);
        // At 5 V a coil pulls as one.
        let pull = self.current() * COIL / (5.0 - SWITCH);
        let of = |on: bool| if on { pull } else { 0.0 };
        let [a, b, c, d] = coils.map(of);
        self.rotor.feel(at, [a - c, b - d]);
        self.look = Some(at + LOOK);
        let is_fight = pull > 0.0 && (coils[0] && coils[2] || coils[1] && coils[3]);
        if is_fight {
            self.fights.get_or_insert(at);
        } else if let Some(since) = self.fights.take() {
            self.is_clash = false;
            if at - since >= Rotor::SETTLES {
                self.clashes = Some(at + TOLD);
            }
        }
    }

    /// Does what it is time for.
    fn wake(&mut self, at: Time) {
        if self.look.is_some_and(|look| look <= at) {
            self.rotor.pass(at);
            self.look = (!self.rotor.is_still()).then(|| at + LOOK);
        }
        if self
            .fights
            .is_some_and(|since| at - since >= Rotor::SETTLES)
        {
            self.is_clash = true;
        }
        self.clashes = self.clashes.filter(|until| at < *until);
    }

    /// When it next has something to do. At rest it has nothing.
    fn next(&self) -> Option<Time> {
        let fights = self.fights.filter(|_| !self.is_clash);
        let settles = fights.map(|since| since + Rotor::SETTLES);
        let all = [self.look, settles, self.clashes];
        all.into_iter().flatten().min()
    }
}

/// The motor on its board, on the bench.
#[derive(Debug)]
pub struct Stepper {
    motor: Motor,
    takes: Taken,
    shown: Steps,
}

impl Stepper {
    /// What its legs say now.
    fn read(&mut self, bench: &mut Bench, at: Time) {
        let coils = IN.map(|leg| bench.is_high(leg));
        let fed = bench.volts(VCC) - bench.volts(GND);
        self.motor.read(at, coils, fed);
        self.show(bench);
    }

    fn show(&mut self, bench: &mut Bench) {
        match self.motor.next() {
            Some(at) => bench.wake_at(at),
            None => bench.sleep(),
        }
        bench.turns_to(self.motor.degrees());
        let steps = Steps {
            lost: self.motor.rotor.lost(),
            is_clashing: self.motor.is_clashing(),
        };
        if steps != self.shown {
            self.shown = steps;
            bench.show(&steps);
        }
    }
}

impl Part for Stepper {
    fn new(_: &mut Bench) -> Self {
        Self {
            motor: Motor::new(),
            takes: Taken::default(),
            shown: Steps::default(),
        }
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, _: bool) {
        self.read(bench, at);
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        self.read(bench, at);
    }

    fn stepped(&mut self, bench: &mut Bench, at: Time, _: f64) {
        self.read(bench, at);
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.motor.wake(at);
        self.show(bench);
    }

    fn pass(&mut self, bench: &mut Bench, _: Span, volts: f64) {
        self.takes.tell(bench, self.motor.amperes(), volts);
    }
}

part!(Stepper);

/// Of what nobody sees from outside. The rest is in `behaviour`.
#[cfg(test)]
mod tests {
    use super::*;

    /// A motor that is fed 5 V, and for how long its coils fought.
    struct Table {
        motor: Motor,
        at: Time,
        fought: Span,
    }

    impl Table {
        fn new(on: u8) -> Self {
            let mut table = Self {
                motor: Motor::new(),
                at: Time::ZERO,
                fought: Span::default(),
            };
            table.coils(on);
            table.wait(Span::from_ms(100));
            table
        }

        /// IN1 in bit 0.
        fn coils(&mut self, on: u8) {
            let coils = std::array::from_fn(|n| on >> n & 1 == 1);
            self.motor.read(self.at, coils, 5.0);
        }

        fn wait(&mut self, span: Span) {
            let until = self.at + span;
            if self.motor.fights.is_some() {
                self.fought = self.fought + span;
            }
            while let Some(at) = self.motor.next().filter(|at| *at <= until) {
                self.motor.wake(at);
            }
            self.at = until;
        }

        fn walk(&mut self, steps: [u8; 4]) {
            for n in 0..400 {
                self.coils(steps[n % 4]);
                self.wait(Span::from_us(3_333));
            }
            self.wait(Span::from_ms(100));
        }
    }

    #[test]
    fn coils_in_the_wrong_order_fight_half_of_the_time() {
        for steps in [
            [0b0101, 0b0110, 0b1010, 0b1001],
            [0b1010, 0b0110, 0b0101, 0b1001],
        ] {
            let mut table = Table::new(0b1001);
            table.walk(steps);
            let fought = table.fought.as_secs_f64();
            assert!((0.6..0.7).contains(&fought), "{fought}");
        }
        // In the right order no coil undoes another.
        let mut table = Table::new(0b0011);
        table.walk([0b0110, 0b1100, 0b1001, 0b0011]);
        assert_eq!(table.fought, Span::default());
    }

    #[test]
    fn it_takes_what_its_coils_do() {
        let mut table = Table::new(0b0011);
        assert_eq!(table.motor.coils, [true, true, false, false]);
        assert!((0.15..0.18).contains(&table.motor.amperes()));
        table.coils(0b0001);
        assert!((0.07..0.09).contains(&table.motor.amperes()));
        table.coils(0);
        assert!(table.motor.amperes().abs() < 1e-9);
    }
}
