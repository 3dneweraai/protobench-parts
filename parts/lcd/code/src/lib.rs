//! A display of two lines of sixteen characters, with the I²C adapter that is
//! soldered to its back.
//!
//! Two chips. The adapter is a PCF8574: a byte written to it over I²C comes
//! out on eight pins. Four of them are the upper half of the data bus of the
//! display, one its backlight, and three the lines RS, RW and E of the chip
//! that drives the glass, an HD44780.

use hd44780::Hd44780;
use protobench_part::{Bench, Part, Span, Time, part};

/// What it takes with the light behind it on, about 22 mA, and with it off,
/// 2 mA, in ohms.
const LIT: f64 = 230.0;
const DARK: f64 = 2_500.0;

// The pins of the adapter, as the common ones are wired.
const RS: u8 = 1 << 0;
const RW: u8 = 1 << 1;
const E: u8 = 1 << 2;
const LIGHT: u8 = 1 << 3;

/// The display and its adapter.
#[derive(Debug)]
pub struct Lcd {
    display: Hd44780,
    /// The eight pins of the adapter, as last written.
    port: u8,
    /// Whether the light behind it was on when its supply last looked.
    was_lit: bool,
}

impl Lcd {
    fn show(&mut self, bench: &mut Bench, at: Time) {
        self.display.show(bench, at, self.port & LIGHT != 0);
    }
}

impl Part for Lcd {
    fn new(_: &mut Bench) -> Self {
        Self {
            display: Hd44780::off(),
            port: 0,
            // The light behind it is on from when power comes.
            was_lit: true,
        }
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        // The pins of the adapter start high: the backlight is on.
        (self.display, self.port) = if is_fed {
            (Hd44780::fed(at), 0xff)
        } else {
            (Hd44780::off(), 0)
        };
        self.show(bench, at);
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        let before = std::mem::replace(&mut self.port, byte);
        if before & E != 0 && byte & E == 0 {
            let is_data = before & RS != 0;
            if before & RW != 0 {
                self.display.was_read(at, is_data);
            // The four lines not connected read as ones.
            } else if let Err(why) = self.display.write(at, before | 0x0f, is_data) {
                bench.refuse(&why);
            }
        }
        self.show(bench, at);
        true
    }

    fn give(&mut self, _: &mut Bench, at: Time) -> u8 {
        // A pin reads low if the adapter holds it low, or the display does:
        // and the display only drives the bus while it is read, with E up.
        if self.port & (RW | E) != RW | E {
            return self.port;
        }
        self.port & (self.display.answer(at, self.port & RS != 0) | 0x0f)
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.display.turn();
        self.show(bench, at);
    }

    fn pass(&mut self, bench: &mut Bench, _: Span, _: f64) {
        let is_lit = self.display.is_lit();
        if is_lit != std::mem::replace(&mut self.was_lit, is_lit) {
            bench.resists(0, if is_lit { LIT } else { DARK });
        }
    }
}

part!(Lcd);
