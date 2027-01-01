//! A relay: its coil, and the contacts it moves.

use protobench_part::{Bench, CLOSED, OPEN, Part, Span, part};

/// The voltages it pulls and lets go at.
const PULLS: f64 = 3.5;
const LETS_GO: f64 = 1.0;
/// Its contacts, by their places among its branches: the one closed at rest,
/// and the one the coil closes.
const AT_REST: usize = 1;
const PULLED: usize = 2;

/// The relay.
#[derive(Debug, Default)]
pub struct Relay {
    is_pulled: bool,
}

impl Part for Relay {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn pass(&mut self, bench: &mut Bench, _: Span, volts: f64) {
        let is_pulled = volts.abs() > if self.is_pulled { LETS_GO } else { PULLS };
        if is_pulled == self.is_pulled {
            return;
        }
        self.is_pulled = is_pulled;
        bench.is_pulled(is_pulled);
        let [rest, pulled] = if is_pulled {
            [OPEN, CLOSED]
        } else {
            [CLOSED, OPEN]
        };
        bench.resists(AT_REST, rest);
        bench.resists(PULLED, pulled);
    }
}

part!(Relay);
