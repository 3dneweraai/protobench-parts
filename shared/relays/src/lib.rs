//! What the modules of relays do alike: a pin that is low lights a light inside
//! an optocoupler, and that feeds the coil of a relay.

use protobench_part::{Bench, CLOSED, Leg, OPEN, Part, Span};

/// The volts that are enough to pull one, and to hold it.
const PULLS: f64 = 3.5;
const HOLDS: f64 = 1.5;
/// What a coil resists, with the transistor that feeds it, and the board with
/// all of them at rest.
const COIL: f64 = 72.0;
const AT_REST: f64 = 20_000.0;

/// A module of so many.
///
/// Its legs are `GND`, an `IN` for each, `VCC`, and then `NO`, `COM` and `NC`
/// of each. Its branches are its supply, the light of each, and then the
/// contact of each that is closed at rest and the one that is open.
#[derive(Debug)]
pub struct Module<const N: usize> {
    are_pulled: [bool; N],
}

impl<const N: usize> Part for Module<N> {
    fn new(_: &mut Bench) -> Self {
        Self {
            are_pulled: [false; N],
        }
    }

    fn pass(&mut self, bench: &mut Bench, _: Span, volts: f64) {
        let was = self.are_pulled;
        for (n, is_pulled) in self.are_pulled.iter_mut().enumerate() {
            let enough = volts > if *is_pulled { HOLDS } else { PULLS };
            *is_pulled = enough && !bench.is_high(Leg(1 + n));
        }
        if was == self.are_pulled {
            return;
        }
        let mut lets = 1.0 / AT_REST;
        for (n, is_pulled) in self.are_pulled.into_iter().enumerate() {
            let [rest, pulled] = if is_pulled {
                lets += 1.0 / COIL;
                [OPEN, CLOSED]
            } else {
                [CLOSED, OPEN]
            };
            let rests = 1 + N + 2 * n;
            bench.resists(rests, rest);
            bench.resists(rests + 1, pulled);
        }
        bench.resists(0, 1.0 / lets);
        bench.is_pulled(self.are_pulled.contains(&true));
    }
}
