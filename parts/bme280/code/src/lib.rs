//! A BME280 on the board of four pins it is sold on, with a regulator and
//! what takes its two wires from 5 V to the 3.3 V of the chip: how warm the
//! air is, how hard it presses and how damp it is.
//!
//! What it does in time is in `weather`, as it is of a BMP280 too.

use protobench_part::{Bench, Part, Time, part};
use weather::Weather;

/// The sensor.
#[derive(Debug)]
pub struct Bme280(Weather);

impl Part for Bme280 {
    fn new(bench: &mut Bench) -> Self {
        Self(Weather::new(bench, true))
    }

    fn set(&mut self, bench: &mut Bench) {
        self.0.set(bench);
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, _: bool) {
        self.0.fed(bench, at);
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        self.0.called(bench, reads);
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        self.0.take(bench, at, byte);
        true
    }

    fn give(&mut self, _: &mut Bench, at: Time) -> u8 {
        self.0.give(at)
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.0.wake(bench, at);
    }
}

part!(Bme280);
