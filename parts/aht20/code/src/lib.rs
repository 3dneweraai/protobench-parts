//! An AHT20 on its small blue board: how warm the air is, and how damp.
//!
//! It measures when it is told to, and takes its time: who reads it before it
//! is done is told that it is busy, and gets what was there before. It
//! measures without an error: a real one is up to 0.3 °C and 2 % out.

use checked::crc;
use protobench_part::{Asked, Bench, Part, Span, Time, part};

/// What it is told, by the first byte of it.
const BEGIN: u8 = 0xbe;
const MEASURE: u8 = 0xac;
const AGAIN: u8 = 0xba;
/// In the first byte that it says: that it is busy, and that it has the
/// numbers it measures by, which every one has from the factory.
const BUSY: u8 = 0x80;
const READY: u8 = 0x18;
/// How long it takes to measure, to get ready, and to begin again.
const MEASURES: Span = Span::from_ms(75);
const BEGINS: Span = Span::from_ms(10);
const WAKES: Span = Span::from_ms(20);
/// As much as 20 bits say.
const WHOLE: f64 = 1_048_576.0;

/// The sensor.
#[derive(Debug, Default)]
pub struct Aht20 {
    /// What the master said since it called, as far as it goes.
    told: [u8; 3],
    count: usize,
    /// What it measured last: the humidity, and the temperature.
    measured: [u32; 2],
    /// Until when it is busy, and whether it is to measure then.
    busy: Option<bool>,
    /// What it says to who called, and how much of it is said.
    says: [u8; 7],
    said: usize,
    asked: Asked,
}

impl Aht20 {
    fn is_busy(&mut self, bench: &mut Bench, until: Time, measures: bool) {
        self.busy = Some(measures);
        bench.wake_at(until);
    }

    /// What it says: how it is, the two numbers of 20 bits, and a check.
    fn sentence(&self) -> [u8; 7] {
        let [damp, warm] = self.measured;
        let both = (u64::from(damp) << 20) | u64::from(warm);
        let how = if self.busy.is_some() { BUSY } else { 0 } | READY;
        let mut said = [0; 7];
        said[0] = how;
        said[1..6].copy_from_slice(&both.to_be_bytes()[3..]);
        said[6] = crc(0xff, &said[..6]);
        said
    }
}

/// So much of a whole, in 20 bits.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn bits(share: f64) -> u32 {
    (share * WHOLE + 0.5).clamp(0.0, WHOLE - 1.0) as u32
}

impl Part for Aht20 {
    fn new(_: &mut Bench) -> Self {
        Self::default()
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        let asked = std::mem::take(&mut self.asked);
        *self = Self {
            asked,
            ..Self::default()
        };
        bench.sleep();
        if is_fed {
            self.is_busy(bench, at + WAKES, false);
        }
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        (self.count, self.said) = (0, 0);
        if reads {
            self.says = self.sentence();
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        if let Some(room) = self.told.get_mut(self.count) {
            *room = byte;
        }
        self.count += 1;
        match (self.told, self.count) {
            ([MEASURE, 0x33, 0x00], 3) if self.busy.is_none() => {
                self.is_busy(bench, at + MEASURES, true);
            }
            ([BEGIN, _, _], 3) if self.busy.is_none() => {
                self.is_busy(bench, at + BEGINS, false);
            }
            ([AGAIN, ..], 1) => {
                self.measured = [0; 2];
                self.is_busy(bench, at + WAKES, false);
            }
            _ => {}
        }
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        let byte = self.says.get(self.said).copied();
        self.said += 1;
        byte.unwrap_or(0xff)
    }

    fn wake(&mut self, bench: &mut Bench, _: Time) {
        if self.busy.take() == Some(true) {
            let (warm, damp) = (bench.setting(0), bench.setting(1));
            self.measured = [bits(damp / 100.0), bits((warm + 50.0) / 200.0)];
        }
    }
}

part!(Aht20);
