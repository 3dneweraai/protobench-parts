//! A speaker: a coil and a cone. The cone goes one way when the voltage across
//! it goes up and back when it comes down, and how often that happens is the
//! note.

use protobench_part::{Bench, Part, Time, Tone, part};

/// The speaker.
#[derive(Debug, Default)]
pub struct Speaker {
    tone: Tone,
    /// The voltage across it before the last change, and the lowest since it
    /// last turned upwards.
    was: f64,
    lowest: f64,
    is_up: bool,
}

impl Part for Speaker {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn stepped(&mut self, bench: &mut Bench, at: Time, volts: f64) {
        let is_up = volts > self.was;
        if is_up && !self.is_up {
            // It was at its lowest right before this.
            self.lowest = self.was;
            self.tone.period = (at - self.tone.last).as_ps();
            self.tone.last = at;
            self.tone.rises += 1;
        }
        if !is_up && self.is_up {
            // And now at its highest: a sound that is no square wave goes there
            // little by little.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let millivolts = ((self.was - self.lowest) * 1e3).clamp(0.0, 1e6) as u32;
            self.tone.swing = millivolts;
            bench.show(&self.tone);
        }
        (self.was, self.is_up) = (volts, is_up);
    }
}

part!(Speaker);
