//! A buzzer with no oscillator of its own: a coil and a plate. The plate goes
//! one way when the voltage across it goes up and back when it comes down, and
//! how often that happens is the note.

use protobench_part::{Bench, Part, Time, Tone, part};

/// The buzzer.
#[derive(Debug, Default)]
pub struct Buzzer {
    tone: Tone,
    /// The voltage across it before the last change, and whether that change
    /// was up.
    was: f64,
    is_up: bool,
}

impl Part for Buzzer {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn stepped(&mut self, bench: &mut Bench, at: Time, volts: f64) {
        let by = volts - self.was;
        // Up after down is one more turn of the note: a step up on top of
        // another is the same push going on.
        if by > 0.0 && !self.is_up {
            self.tone.period = (at - self.tone.last).as_ps();
            self.tone.last = at;
            self.tone.rises += 1;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let millivolts = (by * 1e3).clamp(0.0, 1e6) as u32;
            self.tone.swing = millivolts;
            bench.show(&self.tone);
        }
        (self.was, self.is_up) = (volts, by > 0.0);
    }
}

part!(Buzzer);
