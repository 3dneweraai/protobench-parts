//! The DHT11, the blue one: whole degrees from 0 to 50, whole percents from 20
//! to 90.

use air::{Air, Sort};
use protobench_part::{Bench, Part, Span, Time, part};

/// The sensor.
#[derive(Debug, Default)]
pub struct Dht11(Air);

impl Sort for Dht11 {
    const ASKED: Span = Span::from_ms(18);
    const EVERY: Span = Span::from_ms(1_000);

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn tells(celsius: f64, percent: f64) -> [u8; 4] {
        // Whole numbers, each with a byte of tenths that stays at zero.
        let warm = celsius.clamp(0.0, 50.0).round();
        let damp = percent.clamp(20.0, 90.0).round();
        [damp as u8, 0, warm as u8, 0]
    }
}

impl Part for Dht11 {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, _: bool) {
        self.0.fed(bench, at);
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        self.0.heard::<Self>(bench, at);
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.0.wake(bench, at);
    }
}

part!(Dht11);
