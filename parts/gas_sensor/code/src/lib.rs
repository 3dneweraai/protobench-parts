//! An MQ-2, which smells gas and smoke, on its board.

use comparator::Comparator;
use protobench_part::{Bench, Part, Time, part};

/// The board. What the sensor itself is, `part.json` says.
#[derive(Debug)]
pub struct Gas(Comparator);

impl Part for Gas {
    fn new(_: &mut Bench) -> Self {
        Self(Comparator::low_over())
    }

    fn set(&mut self, bench: &mut Bench) {
        self.0.looks(bench);
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.0.fed(bench, at, is_fed);
    }

    fn wake(&mut self, bench: &mut Bench, _: Time) {
        self.0.looks(bench);
    }
}

part!(Gas);
