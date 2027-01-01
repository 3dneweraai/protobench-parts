//! A display of 128 by 64 dots that shine by themselves, with the chip that
//! drives it, an SH1106, on an I²C bus.
//!
//! It is much like an SSD1306 and no copy of it. Its memory has 132 columns,
//! and this glass is on the 128 in the middle: a program that begins at column
//! 0 is two dots off. A write goes along one page and stops at its end, with no
//! way to go over them all. And a command it does not know is a byte that does
//! nothing, which is what the libraries of the other chip find: the bytes that
//! come after one of these are then commands by themselves.
//!
//! What its memory holds when power comes is noise, as on the real one. A glass
//! of another size is not simulated, nor one shifted by `0xD3`: asking for one
//! stops the run.

use protobench_part::{Bench, Dots, Part, Span, Time, part};

/// The columns of its memory, and the first of them that is on the glass.
const COLUMNS: usize = 132;
const FIRST: usize = 2;
/// What feeds it, in volts.
const SUPPLY: f64 = 5.0;
/// What it takes at 5 V, in amperes: asleep, on with nothing lit, and for all
/// its dots at their brightest on top of that.
const ASLEEP: f64 = 100e-6;
const ON: f64 = 2e-3;
const ALL: f64 = 33e-3;
/// Not for a hair of a change, in amperes: each one solves the circuit.
const HAIR: f64 = 20e-6;

/// What it does with the next byte of a write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    /// It says what follows.
    Control,
    /// A command or dots: one byte and then a control byte again, or all the
    /// bytes there are until the master lets go.
    Byte { once: bool },
}

/// The chip and its glass.
// Each is a setting of the chip that is on or off by itself.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug)]
pub struct Sh1106 {
    glass: Dots,
    /// A byte for each column of each page.
    memory: [[u8; COLUMNS]; 8],
    /// Where the next byte goes: past the last column, nowhere.
    column: u8,
    page: u8,
    /// Where the column goes back to when a program is done changing what it
    /// reads, if it is at it: until then only a write moves it on.
    back: Option<u8>,
    on: bool,
    /// The pump that makes the voltage the dots need, which is on unless a
    /// program says it is not.
    pumps: bool,
    all_lit: bool,
    inverse: bool,
    contrast: u8,
    /// Column 0 at the right end of the chip, and the rows from the last to
    /// the first: both, on this module, show a picture the right way up.
    remapped: bool,
    backwards: bool,
    /// The row of the memory that is shown first.
    first: u8,
    next: Next,
    /// Whether it was told last that dots follow, and not commands: what is
    /// read goes by it too. And whether the next byte that is read is the one
    /// that says nothing.
    of_dots: bool,
    is_blind: bool,
    /// A command that waits for the byte that goes with it.
    command: Option<u8>,
    /// Whether the glass does not show what it should.
    stale: bool,
    /// Whether its memory is still to be filled with what it comes with.
    is_new: bool,
    fed: bool,
    /// What it takes, and what it took when its supply last looked, in
    /// amperes.
    takes: f64,
    took: f64,
}

impl Sh1106 {
    /// A display with no power.
    fn off() -> Self {
        Self {
            glass: Dots {
                lit: [0; 256],
                bright: 0,
            },
            memory: [[0; COLUMNS]; 8],
            column: 0,
            page: 0,
            back: None,
            on: false,
            pumps: true,
            all_lit: false,
            inverse: false,
            contrast: 0x80,
            remapped: false,
            backwards: false,
            first: 0,
            next: Next::Control,
            of_dots: false,
            is_blind: false,
            command: None,
            stale: false,
            is_new: false,
            fed: false,
            takes: ASLEEP,
            took: ASLEEP,
        }
    }

    /// Puts on the glass what the chip shows now.
    fn show(&mut self, bench: &mut Bench) {
        self.stale = false;
        let mut lit = [0; 256];
        let shines = self.fed && self.on && self.pumps;
        if shines {
            // The module is read with the last column of the chip at the left
            // and its last row at the top.
            let rows = shines::rows(|page, group| {
                let at = FIRST + group * 8;
                let of = |eight: &[u8]| eight.try_into().map_or([0; 8], |eight: [u8; 8]| eight);
                let page = &self.memory[page];
                if self.remapped {
                    u64::from_le_bytes(of(&page[at..at + 8]))
                } else {
                    let end = COLUMNS - at;
                    u64::from_be_bytes(of(&page[end - 8..end]))
                }
            });
            for (y, shown) in lit.chunks_exact_mut(4).enumerate() {
                let line = if self.backwards { y } else { 63 - y };
                let row = rows[(line + usize::from(self.first)) % 64];
                for (shown, word) in shown.iter_mut().zip(row) {
                    *shown = if self.all_lit {
                        u32::MAX
                    } else if self.inverse {
                        !word
                    } else {
                        word
                    };
                }
            }
        }
        let bright = if shines {
            u32::from(self.contrast) + 1
        } else {
            0
        };
        self.glass = Dots { lit, bright };
        self.takes = self.amperes();
        bench.show(&self.glass);
    }

    /// What it takes now, in amperes at 5 V: more the more of its dots are
    /// lit, and the brighter.
    fn amperes(&self) -> f64 {
        if self.glass.bright == 0 {
            return ASLEEP;
        }
        let lit: u32 = self.glass.lit.iter().map(|word| word.count_ones()).sum();
        let share = f64::from(lit) / 8_192.0;
        ON + ALL * share * (f64::from(self.glass.bright) / 256.0)
    }

    /// The place of the next byte, if it is in the memory.
    fn here(&mut self) -> Option<&mut u8> {
        self.memory[usize::from(self.page)].get_mut(usize::from(self.column))
    }

    fn step(&mut self) {
        if usize::from(self.column) < COLUMNS {
            self.column += 1;
        }
    }

    /// A byte of dots, to where the next one goes.
    fn write(&mut self, byte: u8) {
        if let Some(here) = self.here() {
            *here = byte;
            self.stale = true;
        }
        self.step();
    }

    /// A byte of a command: the command, or the one that goes with it.
    fn told(&mut self, byte: u8) -> Result<(), String> {
        match self.command.take() {
            Some(command) => self.set(command, byte),
            None if matches!(byte, 0x81 | 0xa8 | 0xad | 0xd3 | 0xd5 | 0xd9 | 0xda | 0xdb) => {
                self.command = Some(byte);
                Ok(())
            }
            None => {
                self.obey(byte);
                Ok(())
            }
        }
    }

    /// A command of one byte.
    fn obey(&mut self, command: u8) {
        self.stale = true;
        match command {
            0x00..=0x0f => self.column = self.column & 0xf0 | command,
            0x10..=0x1f => self.column = self.column & 0x0f | command << 4,
            0x40..=0x7f => self.first = command & 0x3f,
            0xa0 | 0xa1 => self.remapped = command & 1 == 1,
            0xa4 | 0xa5 => self.all_lit = command & 1 == 1,
            0xa6 | 0xa7 => self.inverse = command & 1 == 1,
            0xae | 0xaf => self.on = command & 1 == 1,
            0xb0..=0xb7 => self.page = command & 7,
            0xc0..=0xcf => self.backwards = command & 8 != 0,
            0xe0 => self.back = Some(self.column),
            0xee => self.column = self.back.take().unwrap_or(self.column),
            // How much its pump gives is nothing to see here, and the rest is
            // no command of this chip.
            _ => {}
        }
    }

    /// A command and the byte that goes with it.
    fn set(&mut self, command: u8, to: u8) -> Result<(), String> {
        self.stale = true;
        match command {
            0x81 => self.contrast = to,
            0xad => self.pumps = to & 1 == 1,
            0xa8 if to & 0x3f != 63 => {
                return Err(format!(
                    "the display driving {} rows, by 0xA8 {to:#04x}: this glass has 64, and \
                     wants 0xA8 0x3F",
                    u16::from(to & 0x3f) + 1
                ));
            }
            0xd3 if to & 0x3f != 0 => {
                return Err(format!(
                    "the display shifted by {} rows, by 0xD3 {to:#04x}",
                    to & 0x3f
                ));
            }
            0xda if to & 0x10 == 0 => {
                return Err(format!(
                    "the rows of the display wired as 0xDA {to:#04x} says: on this glass they \
                     are as 0xDA 0x12 says"
                ));
            }
            // How fast it goes over its rows, and how it charges them.
            _ => {}
        }
        Ok(())
    }
}

impl Part for Sh1106 {
    fn new(_: &mut Bench) -> Self {
        Self::off()
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, is_fed: bool) {
        let shone = self.glass.bright != 0;
        *self = Self {
            took: self.took,
            fed: is_fed,
            is_new: is_fed,
            ..Self::off()
        };
        // Fed by a pin that moves, this comes thousands of times in a
        // millisecond: what takes long waits for what needs it.
        if shone {
            self.show(bench);
        }
    }

    fn called(&mut self, _: &mut Bench, _: Time, _: bool) {
        self.next = Next::Control;
        self.is_blind = true;
        if std::mem::take(&mut self.is_new) {
            shines::noise(self.memory.as_flattened_mut());
        }
    }

    fn take(&mut self, bench: &mut Bench, _: Time, byte: u8) -> bool {
        match self.next {
            Next::Control if byte.trailing_zeros() >= 6 => {
                self.of_dots = byte & 0x40 != 0;
                self.next = Next::Byte {
                    once: byte & 0x80 != 0,
                };
            }
            Next::Control => bench.refuse(&format!(
                "the byte {byte:#04x} where the display waits for one that says what follows: \
                 0x00 before commands, 0x40 before dots"
            )),
            Next::Byte { once } => {
                if self.of_dots {
                    self.write(byte);
                } else if let Err(why) = self.told(byte) {
                    bench.refuse(&why);
                }
                if once {
                    self.next = Next::Control;
                }
            }
        }
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        if !self.of_dots {
            // Its status: bit 6 is up while the glass is off, and the lowest
            // are what this chip is told from others by.
            return u8::from(!self.on) << 6 | 0x08;
        }
        // The first is what was read before, and says nothing.
        if std::mem::take(&mut self.is_blind) {
            return 0;
        }
        let byte = self.here().map_or(0, |here| *here);
        if self.back.is_none() {
            self.step();
        }
        byte
    }

    fn released(&mut self, bench: &mut Bench, _: Time) {
        // The glass is looked at between two talks, not in the middle of one.
        if self.stale {
            self.show(bench);
        }
    }

    fn pass(&mut self, bench: &mut Bench, _: Span, _: f64) {
        if (self.takes - self.took).abs() >= HAIR {
            self.took = self.takes;
            bench.resists(0, SUPPLY / self.takes);
        }
    }
}

part!(Sh1106);
