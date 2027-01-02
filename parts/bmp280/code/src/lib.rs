//! A BMP280 on the small board of six pins it is sold on, which feeds the chip
//! with what it is given: how warm the air is, and how hard it presses.
//!
//! What it does in time is in `weather`, as it is of a BME280 too. It also
//! speaks SPI, which is not here: from the moment its CSB is low it answers
//! nobody on the two wires, until its power goes and comes.

use protobench_part::{Bench, Leg, Part, Time, part};
use weather::Weather;

const CSB: Leg = Leg(4);

/// The sensor.
#[derive(Debug)]
pub struct Bmp280 {
    weather: Weather,
    /// Whether it was told to speak SPI.
    is_away: bool,
}

impl Part for Bmp280 {
    fn new(bench: &mut Bench) -> Self {
        Self {
            weather: Weather::new(bench, false),
            is_away: false,
        }
    }

    fn set(&mut self, bench: &mut Bench) {
        self.weather.set(bench);
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, _: bool) {
        self.weather.fed(bench, at);
        self.is_away = false;
    }

    fn heard(&mut self, bench: &mut Bench, _: Time) {
        self.is_away |= !bench.is_high(CSB);
    }

    fn answers(&mut self, bench: &mut Bench, _: Time, _: bool) -> bool {
        // Or it was low since before its power came.
        self.is_away |= !bench.is_high(CSB);
        !self.is_away
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        self.weather.called(bench, reads);
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        self.weather.take(bench, at, byte);
        true
    }

    fn give(&mut self, _: &mut Bench, at: Time) -> u8 {
        self.weather.give(at)
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.weather.wake(bench, at);
    }
}

part!(Bmp280, answers);
