//! The ultrasonic distance sensor everyone has, an HC-SR04: a pulse on `TRIG`
//! makes it shout, and `ECHO` stays high for as long as the sound takes to come
//! back.

use protobench_part::{Bench, Leg, Part, Span, Time, part};

const VCC: Leg = Leg(0);
const TRIG: Leg = Leg(1);
const ECHO: Leg = Leg(2);
const GND: Leg = Leg(3);

/// Of its output, in ohms.
const OUTPUT: f64 = 100.0;
/// The shortest pulse on `TRIG` that it hears. Ten microseconds, says the
/// datasheet.
const HEARS: Span = Span::from_us(9);
/// From falling `TRIG` to rising `ECHO`: eight waves at 40 kHz, and some.
const DELAY: Span = Span::from_us(450);
/// With nothing in front, `ECHO` gives up after this.
const SILENCE: Span = Span::from_ms(38);
/// The farthest it hears, in centimeters.
const FARTHEST: f64 = 400.0;

/// The sensor.
#[derive(Debug, Default)]
pub struct Ranger {
    /// When `TRIG` went high.
    rose: Option<Time>,
    /// When `ECHO` goes high, and when it goes low again.
    echo: Option<(Time, Time)>,
}

/// How long the echo of something so many centimeters away takes.
fn echo_time(far: f64) -> Span {
    if !(2.0..=FARTHEST).contains(&far) {
        return SILENCE;
    }
    // There and back at 343 m/s: 58.3 µs a centimeter. At most 400 of them.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Span::from_ps((far * 2.0 / 34_300.0 * 1e12) as u64)
}

impl Part for Ranger {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        *self = Self::default();
        bench.sleep();
        bench.pull(ECHO, GND, OUTPUT);
        if is_fed && bench.is_high(TRIG) {
            self.rose = Some(at);
        }
    }

    fn heard(&mut self, bench: &mut Bench, at: Time) {
        if bench.is_high(TRIG) {
            self.rose = Some(at);
        } else if let Some(rose) = self.rose.take()
            && self.echo.is_none()
            && at - rose >= HEARS
        {
            let up = at + DELAY;
            self.echo = Some((up, up + echo_time(bench.setting(0))));
            bench.wake_at(up);
        }
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        let Some((_, down)) = self.echo else {
            return;
        };
        if at < down {
            bench.pull(ECHO, VCC, OUTPUT);
            bench.wake_at(down);
        } else {
            self.echo = None;
            bench.pull(ECHO, GND, OUTPUT);
        }
    }
}

part!(Ranger);
