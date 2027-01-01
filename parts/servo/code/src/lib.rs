//! A hobby servo, an SG90: how long each pulse on its signal is says where to
//! go, 0.5 ms for one end and 2.5 ms for the other.

use protobench_part::{Bench, Leg, Part, Span, Time, part};

const SIG: Leg = Leg(2);

/// The least it moves with, in volts.
const LEAST: f64 = 4.0;
/// What it takes holding still, and moving, in ohms.
const HOLDING: f64 = 500.0;
const SLEWING: f64 = 28.0;
/// Degrees a second: 60° in 0.12 s.
const SLEW: f64 = 500.0;

/// The servo.
#[derive(Debug, Default)]
pub struct Servo {
    rose: Option<Time>,
    /// Where it was last told to go, and where it is, in degrees.
    told: f64,
    angle: f64,
}

impl Part for Servo {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.rose = (is_fed && bench.is_high(SIG)).then_some(at);
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        if bench.is_high(SIG) {
            self.rose = Some(at);
        } else if let Some(rose) = self.rose.take() {
            let pulse = (at - rose).as_secs_f64() * 1e3;
            if (0.3..3.0).contains(&pulse) {
                let degrees = (pulse - 0.5) / 2.0 * 180.0;
                self.told = degrees.clamp(0.0, 180.0);
            }
        }
    }

    fn pass(&mut self, bench: &mut Bench, span: Span, volts: f64) {
        let seconds = span.as_secs_f64();
        let way = self.told - self.angle;
        let is_moving = volts > LEAST && way.abs() > 0.5;
        if is_moving {
            self.angle += way.clamp(-SLEW * seconds, SLEW * seconds);
        }
        bench.turns_to(self.angle);
        bench.resists(0, if is_moving { SLEWING } else { HOLDING });
    }
}

part!(Servo);
