//! A BH1750 on its small blue board, the GY-302: how much light falls on it,
//! in lux.
//!
//! It is told one thing with one byte, and whoever reads it gets two: what it
//! measured last, which is 0 until it is done for the first time. It measures
//! without an error: a real one is up to a fifth out.

use protobench_part::{Asked, Bench, Part, Span, Time, part};

/// How long its window to the light is open for, until it is told another.
const WINDOW: u8 = 69;

/// How it measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    /// To 1 lux.
    Fine,
    /// To half a lux.
    Finer,
    /// To 4 lux, and sooner.
    Coarse,
}

/// The sensor.
#[derive(Debug)]
pub struct Bh1750 {
    is_on: bool,
    /// What it measures, and whether it goes on.
    how: Option<(How, bool)>,
    window: u8,
    measured: u16,
    /// What it says to who reads it, and which of the two bytes is next.
    says: [u8; 2],
    said: usize,
    asked: Asked,
}

impl Bh1750 {
    /// How long it takes, as it usually does: the longer its window is open.
    fn takes(&self, how: How) -> Span {
        let us = if how == How::Coarse { 16_000 } else { 120_000 };
        Span::from_us(us * u64::from(self.window) / u64::from(WINDOW))
    }

    fn off(&mut self, bench: &mut Bench) {
        (self.is_on, self.how) = (false, None);
        bench.sleep();
    }

    /// What it reads for the light as it is.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn reads(&self, lux: f64, how: How) -> u16 {
        let open = f64::from(self.window) / f64::from(WINDOW);
        let counts = (lux * 1.2 * open + 1e-6).min(65_535.0);
        match how {
            How::Fine => counts as u16,
            How::Finer => (counts * 2.0).min(65_535.0) as u16,
            How::Coarse => counts as u16 & !3,
        }
    }
}

impl Part for Bh1750 {
    fn new(_: &mut Bench) -> Self {
        Self {
            is_on: false,
            how: None,
            window: WINDOW,
            measured: 0,
            says: [0; 2],
            said: 0,
            asked: Asked::default(),
        }
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, _: bool) {
        self.off(bench);
        (self.window, self.measured) = (WINDOW, 0);
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        if reads {
            (self.says, self.said) = (self.measured.to_be_bytes(), 0);
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        match byte {
            0x00 => self.off(bench),
            0x01 => self.is_on = true,
            // It forgets only while it is on.
            0x07 if self.is_on => self.measured = 0,
            // Three bits of the window, and then the other five.
            0x40..=0x47 => self.window = (self.window & 0x1f) | (byte << 5),
            0x60..=0x7f => self.window = (self.window & 0xe0) | (byte & 0x1f),
            0x10 | 0x11 | 0x13 | 0x20 | 0x21 | 0x23 => {
                let how = match byte & 3 {
                    0 => How::Fine,
                    1 => How::Finer,
                    _ => How::Coarse,
                };
                self.is_on = true;
                self.how = Some((how, byte < 0x20));
                bench.wake_at(at + self.takes(how));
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

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        let Some((how, goes_on)) = self.how else {
            return;
        };
        self.measured = self.reads(bench.setting(0), how);
        if goes_on {
            bench.wake_at(at + self.takes(how));
        } else {
            self.off(bench);
        }
    }
}

part!(Bh1750);
