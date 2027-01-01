//! A stepper motor with two coils, as a 3D printer has: 200 steps a turn and
//! 1.7 A a coil, a NEMA 17 as most printers have.
//!
//! Its coils are resistors on the bench: this is what they turn. With nothing
//! on its shaft it starts at up to some 1,200 steps a second, and taken there
//! little by little it goes on at some 2,500: what is usual on a table, and
//! not what each motor does, which depends on its volts too.

use protobench_part::{Bench, Part, Steps, Time, part};
use rotor::{LOOK, Make, Rotor};

/// The voltage across each coil, by its place among those it hears leave.
const COILS: [usize; 2] = [0, 1];
/// What each coil is, in ohms.
const COIL: f64 = 1.5;
/// The current each is made for, in amperes.
const RATED: f64 = 1.7;
/// Less than this is no other field, as a part of what its coils are made for.
const SAME: f64 = 1e-3;
/// Steps in a turn.
const STEPS: f64 = 200.0;

const MAKE: Make = Make {
    pull: 1_000_000.0,
    drag: 300.0,
    friction: 55_000.0,
};

/// The motor.
#[derive(Debug)]
pub struct Nema17 {
    rotor: Rotor,
    /// The current its coils were last felt with, as a part of what they are
    /// made for.
    field: [f64; 2],
    shown: Steps,
}

impl Nema17 {
    /// It hears of its coils again once they pull another way.
    fn minds(&self, bench: &mut Bench) {
        for (coil, field) in COILS.into_iter().zip(self.field) {
            let [from, to] = [field - SAME, field + SAME].map(|at| at * RATED * COIL);
            bench.leaves(coil, from, to);
        }
    }

    /// Where it is, in degrees from where it was made, and how its steps go.
    /// More is where a current that goes in by A+ and then by B+ takes it.
    fn show(&mut self, bench: &mut Bench) {
        bench.turns_to(self.rotor.place() / STEPS * 360.0);
        let steps = Steps {
            lost: self.rotor.lost(),
            is_clashing: false,
        };
        if steps != self.shown {
            self.shown = steps;
            bench.show(&steps);
        }
    }
}

impl Part for Nema17 {
    fn new(bench: &mut Bench) -> Self {
        let motor = Self {
            rotor: Rotor::new(MAKE),
            field: [0.0; 2],
            shown: Steps::default(),
        };
        motor.minds(bench);
        motor
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        // As its wires move, all that do together, and then while it does.
        let field = COILS.map(|coil| bench.stands_at(coil) / COIL / RATED);
        let moved = |(a, b): (f64, f64)| (a - b).abs() > SAME;
        if field.into_iter().zip(self.field).any(moved) {
            self.field = field;
            self.rotor.feel(at, field);
            self.minds(bench);
        }
        self.rotor.pass(at);
        if !self.rotor.is_still() {
            bench.wake_at(at + LOOK);
        }
        self.show(bench);
    }
}

part!(Nema17);
