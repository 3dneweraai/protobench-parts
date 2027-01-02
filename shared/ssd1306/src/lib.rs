//! A small display of 128 by 64 dots that shine by themselves, or by 32, with
//! the chip that drives it, an SSD1306, on an I²C bus.
//!
//! The chip keeps a bit for each dot, eight to a byte: a byte is a column of
//! eight dots, the lowest bit at the top, and eight of these rows of bytes,
//! the pages, fill the glass. After its address a control byte says what
//! follows: 0x00 commands, 0x40 dots.
//!
//! What its memory holds when power comes is noise, as on the real one: a
//! program clears it before it turns the glass on. Told to, it scrolls by
//! itself, a column at a time. To be driven as a glass of another size than its
//! own stops the run, and so does to be shifted, by `0xD3`.

use protobench_part::{Bench, Dots, Part, Span, Time};

/// Dots across, and the rows its memory has.
const ACROSS: usize = 128;
const DOWN: usize = 64;
/// What feeds it, in volts.
const SUPPLY: f64 = 5.0;
/// What it takes at 5 V, in amperes: asleep, on with nothing lit, and for all
/// the dots it can drive at their brightest on top of that.
const ASLEEP: f64 = 100e-6;
const ON: f64 = 1.5e-3;
const ALL: f64 = 22e-3;
/// Not for a hair of a change, in amperes: each one solves the circuit.
const HAIR: f64 = 20e-6;

/// How the place of the next byte moves on after each one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fills {
    /// Along a page, then down to the next.
    Across,
    /// Down the pages, then on to the next column.
    Down,
    /// Along one page, around and around.
    Page,
}

/// How it scrolls by itself, once it is told to start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Scroll {
    /// Towards the last column, or towards the first.
    onwards: bool,
    /// The first and the last page that go sideways.
    pages: (u8, u8),
    /// How many pictures it shows between two steps.
    frames: u64,
    /// How many rows it goes up in each step.
    up: u8,
}

/// What it does with the next byte of a write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    /// It says what follows.
    Control,
    /// A command or dots: one byte and then a control byte again, or all the
    /// bytes there are until the master lets go.
    Byte { dots: bool, once: bool },
}

/// The chip and its glass, of so many rows: 64 or 32.
// Each is a setting of the chip that is on or off by itself.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug)]
pub struct Oled<const ROWS: usize> {
    glass: Dots,
    /// A byte for each column of each page, by the line of the glass it
    /// drives: the segment, which is not the column when they are remapped.
    memory: [u8; 1024],
    fills: Fills,
    /// The columns and the pages a write goes over, from the first to the
    /// last, and where the next byte goes.
    columns: (u8, u8),
    pages: (u8, u8),
    column: u8,
    page: u8,
    on: bool,
    /// The pump that makes the voltage the dots need: on this module nothing
    /// shines without it.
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
    /// How it scrolls, as last set up, and when it next moves if it does.
    scroll: Option<Scroll>,
    moves: Option<Time>,
    /// The rows that go up when it scrolls that way: how many above them stay
    /// and how many they are. And how far up they went.
    area: (u8, u8),
    risen: u8,
    /// What says how fast it shows a picture: its clock, by 0xD5, and how
    /// long it charges a dot, by 0xD9.
    clock: u8,
    charge: u8,
    next: Next,
    /// A command that takes more bytes, the ones that came and how many are
    /// to come.
    command: (u8, [u8; 6], usize, usize),
    /// Whether the glass shows what it should.
    stale: bool,
    /// Whether its memory is still to be filled with what it comes with.
    is_new: bool,
    fed: bool,
    /// What it takes, and what it took when its supply last looked, in
    /// amperes.
    takes: f64,
    took: f64,
}

impl<const ROWS: usize> Oled<ROWS> {
    /// How its rows are wired to the chip, as 0xDA says it: every other one
    /// from each side, or one after the other where half of them are left out.
    const WIRED: u8 = if ROWS == 64 { 0x12 } else { 0x02 };

    /// A display with no power.
    fn off() -> Self {
        Self {
            glass: Dots {
                lit: [0; 256],
                bright: 0,
            },
            memory: [0; 1024],
            fills: Fills::Page,
            columns: (0, 127),
            pages: (0, 7),
            column: 0,
            page: 0,
            on: false,
            pumps: false,
            all_lit: false,
            inverse: false,
            contrast: 0x7f,
            remapped: false,
            backwards: false,
            first: 0,
            scroll: None,
            moves: None,
            area: (0, 64),
            risen: 0,
            clock: 0x80,
            charge: 0x22,
            next: Next::Control,
            command: (0, [0; 6], 0, 0),
            stale: false,
            is_new: false,
            fed: false,
            takes: ASLEEP,
            took: ASLEEP,
        }
    }

    /// Puts in its memory whatever was left in each bit: the same noise every
    /// time, so that a run is the same run again.
    fn fill(&mut self) {
        self.is_new = false;
        shines::noise(&mut self.memory);
    }

    /// How long it takes to show so many pictures: its 370 kHz, divided, for
    /// the rows of each, a row being the two charges and then 50 ticks of
    /// light.
    fn shows(&self, frames: u64) -> Span {
        let divided = u64::from(self.clock & 0x0f) + 1;
        let row = u64::from(self.charge & 0x0f) + u64::from(self.charge >> 4) + 50;
        Span::from_ns(frames * divided * row * ROWS as u64 * 1_000_000 / 370)
    }

    /// Asks to be woken when it next scrolls.
    fn asks(&self, bench: &mut Bench) {
        match self.moves {
            Some(at) => bench.wake_at(at),
            None => bench.sleep(),
        }
    }

    /// One step of what it scrolls by itself. The bytes go around in its
    /// memory; the rows only on the glass.
    fn step(&mut self, bench: &mut Bench, scroll: Scroll) {
        let (first, last) = scroll.pages;
        let pages = self.memory.chunks_mut(ACROSS);
        for page in pages.take(usize::from(last) + 1).skip(usize::from(first)) {
            // Column 0 is the last segment when they are remapped.
            if scroll.onwards == self.remapped {
                page.rotate_left(1);
            } else {
                page.rotate_right(1);
            }
        }
        if self.area.1 > 0 {
            self.risen = (self.risen + scroll.up) % self.area.1;
        }
        self.show(bench);
    }

    /// Puts on the glass what the chip shows now.
    fn show(&mut self, bench: &mut Bench) {
        self.stale = false;
        let mut lit = [0_u32; 256];
        let shines = self.fed && self.on && self.pumps;
        if shines {
            let rows = shines::rows(|page, group| {
                // The last segment is at the left.
                let end = (page + 1) * ACROSS - group * 8;
                let eight = self.memory[end - 8..end].try_into();
                u64::from_be_bytes(eight.unwrap_or_default())
            });
            for (y, shown) in lit.as_chunks_mut::<4>().0.iter_mut().take(ROWS).enumerate() {
                // The module is read with the last row of the chip at the top.
                let line = if self.backwards { y } else { ROWS - 1 - y };
                let (still, goes) = (usize::from(self.area.0), usize::from(self.area.1));
                let line = if (still..still + goes).contains(&line) {
                    still + (line - still + usize::from(self.risen)) % goes
                } else {
                    line
                };
                let row = (line + usize::from(self.first)) % DOWN;
                for (shown, word) in shown.iter_mut().zip(rows[row]) {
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
        #[allow(clippy::cast_precision_loss)]
        let share = f64::from(lit) / (ACROSS * DOWN) as f64;
        ON + ALL * share * (f64::from(self.glass.bright) / 256.0)
    }

    /// A byte of dots, to where the next one goes.
    fn write(&mut self, byte: u8) {
        let column = usize::from(self.column);
        let segment = if self.remapped {
            ACROSS - 1 - column
        } else {
            column
        };
        self.memory[usize::from(self.page) * ACROSS + segment] = byte;
        self.stale = true;
        let (first_column, last_column) = self.columns;
        let (first_page, last_page) = self.pages;
        match self.fills {
            Fills::Page => self.column = (self.column + 1) % 128,
            Fills::Across => {
                if self.column == last_column {
                    self.column = first_column;
                    self.page = if self.page == last_page {
                        first_page
                    } else {
                        (self.page + 1) % 8
                    };
                } else {
                    self.column = (self.column + 1) % 128;
                }
            }
            Fills::Down => {
                if self.page == last_page {
                    self.page = first_page;
                    self.column = if self.column == last_column {
                        first_column
                    } else {
                        (self.column + 1) % 128
                    };
                } else {
                    self.page = (self.page + 1) % 8;
                }
            }
        }
    }

    /// How many more bytes a command takes.
    fn more(command: u8) -> usize {
        match command {
            0x20 | 0x81 | 0x8d | 0xa8 | 0xd3 | 0xd5 | 0xd9 | 0xda | 0xdb => 1,
            0x21 | 0x22 | 0xa3 => 2,
            0x29 | 0x2a => 5,
            0x26 | 0x27 => 6,
            _ => 0,
        }
    }

    /// A byte of a command: the command, or one of the bytes it takes.
    fn told(&mut self, at: Time, byte: u8) -> Result<(), String> {
        let (command, mut given, mut count, left) = self.command;
        if left == 0 {
            let more = Self::more(byte);
            if more == 0 {
                return self.obey(at, byte, &[]);
            }
            self.command = (byte, [0; 6], 0, more);
            return Ok(());
        }
        given[count] = byte;
        count += 1;
        self.command = (command, given, count, left - 1);
        if left == 1 {
            self.obey(at, command, &given[..count])?;
        }
        Ok(())
    }

    /// A whole command, with the bytes it takes.
    fn obey(&mut self, at: Time, command: u8, given: &[u8]) -> Result<(), String> {
        let refuse = |what: String| Err(what);
        let byte_of = |n: usize| given.get(n).copied().unwrap_or(0);
        let (first, second) = (byte_of(0), byte_of(1));
        self.stale = true;
        match command {
            0x00..=0x0f => self.column = self.column & 0x70 | command,
            0x10..=0x1f => self.column = self.column & 0x0f | (command & 0x07) << 4,
            0x20 => {
                self.fills = match first & 3 {
                    0 => Fills::Across,
                    1 => Fills::Down,
                    _ => Fills::Page,
                }
            }
            0x21 => {
                self.columns = (first & 0x7f, second & 0x7f);
                self.column = first & 0x7f;
            }
            0x22 => {
                self.pages = (first & 7, second & 7);
                self.page = first & 7;
            }
            0x26 | 0x27 | 0x29 | 0x2a => {
                let frames = [5, 64, 128, 256, 3, 4, 25, 2][usize::from(byte_of(2) & 7)];
                self.scroll = Some(Scroll {
                    onwards: matches!(command, 0x26 | 0x29),
                    pages: (second & 7, byte_of(3) & 7),
                    frames,
                    up: if command < 0x29 { 0 } else { byte_of(4) & 0x3f },
                });
            }
            // It stops where it is: the bytes that went around stay so, and
            // the rows are where they were.
            0x2e => (self.moves, self.risen) = (None, 0),
            0x2f => {
                let Some(scroll) = self.scroll else {
                    return refuse(
                        "the display told to scroll, by 0x2F, before it was told how, by 0x26, \
                         0x27, 0x29 or 0x2A"
                            .into(),
                    );
                };
                self.moves = Some(at + self.shows(scroll.frames));
            }
            0xa3 => {
                let (still, goes) = (first & 0x3f, second & 0x7f);
                if still + goes > 64 {
                    return refuse(format!(
                        "the display scrolling {goes} rows below {still} that stay, by 0xA3: it \
                         has 64"
                    ));
                }
                (self.area, self.risen) = ((still, goes), 0);
            }
            0xd5 => self.clock = first,
            0xd9 => self.charge = first,
            0x40..=0x7f => self.first = command & 0x3f,
            0x81 => self.contrast = first,
            0x8d => self.pumps = first & 0x04 != 0,
            0xa0 | 0xa1 => self.remapped = command & 1 == 1,
            0xa4 | 0xa5 => self.all_lit = command & 1 == 1,
            0xa6 | 0xa7 => self.inverse = command & 1 == 1,
            0xa8 if usize::from(first & 0x3f) + 1 != ROWS => {
                return refuse(format!(
                    "the display driving {} rows, by 0xA8 {first:#04x}: this glass has {ROWS}, \
                     and wants 0xA8 0x{:02X}",
                    u16::from(first & 0x3f) + 1,
                    ROWS - 1
                ));
            }
            0xae | 0xaf => self.on = command & 1 == 1,
            0xb0..=0xb7 => self.page = command & 7,
            0xc0 | 0xc8 => self.backwards = command & 8 != 0,
            0xd3 if first & 0x3f != 0 => {
                return refuse(format!(
                    "the display shifted down by {} rows, by 0xD3 {first:#04x}",
                    first & 0x3f
                ));
            }
            0xda if first != Self::WIRED => {
                return refuse(format!(
                    "the rows of the display wired as 0xDA {first:#04x} says: on this glass, of \
                     128 by {ROWS}, they are as 0xDA 0x{:02X} says",
                    Self::WIRED
                ));
            }
            // What this glass is, said as it is, and what is nothing to see.
            0xa8 | 0xd3 | 0xda | 0xdb | 0xe3 => {}
            _ => return refuse(format!("the command {command:#04x} of the display")),
        }
        Ok(())
    }
}

impl<const ROWS: usize> Part for Oled<ROWS> {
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
        bench.sleep();
        // Fed by a pin that moves, this comes thousands of times in a
        // millisecond: what takes long waits for what needs it.
        if shone {
            self.show(bench);
        }
    }

    fn called(&mut self, _: &mut Bench, _: Time, _: bool) {
        self.next = Next::Control;
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        if self.is_new {
            self.fill();
        }
        match self.next {
            Next::Control if byte.trailing_zeros() >= 6 => {
                self.next = Next::Byte {
                    dots: byte & 0x40 != 0,
                    once: byte & 0x80 != 0,
                };
            }
            Next::Control => bench.refuse(&format!(
                "the byte {byte:#04x} where the display waits for one that says what follows: \
                 0x00 before commands, 0x40 before dots"
            )),
            Next::Byte { dots, once } => {
                if dots {
                    self.write(byte);
                } else if let Err(why) = self.told(at, byte) {
                    bench.refuse(&why);
                } else {
                    // One of them may start it scrolling, or stop it.
                    self.asks(bench);
                }
                if once {
                    self.next = Next::Control;
                }
            }
        }
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        // Its status: bit 6 is up while the glass is off.
        u8::from(!self.on) << 6
    }

    fn released(&mut self, bench: &mut Bench, _: Time) {
        // The glass is looked at between two talks, not in the middle of one.
        if self.stale {
            self.show(bench);
        }
    }

    fn wake(&mut self, bench: &mut Bench, _: Time) {
        if let (Some(due), Some(scroll)) = (self.moves, self.scroll) {
            self.step(bench, scroll);
            self.moves = Some(due + self.shows(scroll.frames));
            self.asks(bench);
        }
    }

    fn pass(&mut self, bench: &mut Bench, _: Span, _: f64) {
        if (self.takes - self.took).abs() >= HAIR {
            self.took = self.takes;
            bench.resists(0, SUPPLY / self.takes);
        }
    }
}
