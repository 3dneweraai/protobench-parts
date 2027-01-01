//! The DHT22, the white one, also sold as AM2302: tenths, from -40 to 80
//! degrees and from 0 to 100 percent.

use air::{Air, Sort};
use protobench_part::{Bench, Part, Span, Time, part};

/// The sensor.
#[derive(Debug, Default)]
pub struct Dht22(Air);

impl Sort for Dht22 {
    const ASKED: Span = Span::from_us(800);
    const EVERY: Span = Span::from_ms(2_000);

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn tells(celsius: f64, percent: f64) -> [u8; 4] {
        // Tenths, in two bytes each; below zero the top bit is set.
        let warm = (celsius.clamp(-40.0, 80.0) * 10.0).round();
        let damp = (percent.clamp(0.0, 100.0) * 10.0).round() as u16;
        let warm = warm.abs() as u16 | u16::from(warm < 0.0) << 15;
        let [damp, warm] = [damp.to_be_bytes(), warm.to_be_bytes()];
        [damp[0], damp[1], warm[0], warm[1]]
    }
}

impl Part for Dht22 {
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

part!(Dht22);
