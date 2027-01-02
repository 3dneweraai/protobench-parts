//! A display of lines of characters, two of sixteen or four of twenty, with the
//! I²C adapter that is soldered to its back.
//!
//! Two chips. The adapter is a PCF8574: a byte written to it over I²C comes
//! out on eight pins. Four of them are the upper half of the data bus of the
//! display, one its backlight, and three the lines RS, RW and E of the chip
//! that drives the glass, an HD44780. That one takes what is on the data bus
//! each time E falls, half a byte at a time.
//!
//! The dots of each character are drawn after the usual font of 5 × 7 that
//! these displays have; they were not read out of a chip. The katakana and
//! most symbols above 0x7F are not drawn at all, and writing one stops the
//! run, as does talking to the display while it is still busy.

mod font;

use protobench_part::{Bench, Characters, Part, Span, Time};

use font::FONT;

/// How long a blinking cursor is dark, and then not.
const BLINK: Span = Span::from_us(409_600);
/// What it takes with the light behind it off, 2 mA, in ohms.
const DARK: f64 = 2_500.0;

// The pins of the adapter, as the common ones are wired.
const RS: u8 = 1 << 0;
const RW: u8 = 1 << 1;
const E: u8 = 1 << 2;
const LIGHT: u8 = 1 << 3;

/// What the display takes its time with, and for how long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Busy {
    Starting,
    Clearing,
    Other,
}

impl Busy {
    fn lasts(self) -> Span {
        match self {
            Self::Starting => Span::from_ms(10),
            Self::Clearing => Span::from_us(1_520),
            Self::Other => Span::from_us(37),
        }
    }

    fn says(self) -> &'static str {
        match self {
            Self::Starting => "starting, which takes 10 ms from when power comes",
            Self::Clearing => "clearing or going home, which takes 1.52 ms",
            Self::Other => "the instruction before, which takes 37 µs",
        }
    }
}

/// The display and its adapter: so many characters in a line, so many lines, the
/// words its dots take and the characters it has in all.
// Each is a setting of the display that is on or off by itself.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug)]
pub struct Lcd<const COLUMNS: u8, const LINES: u8, const DOTS: usize, const PLACES: usize> {
    /// What is on its glass, and whether that is not what it should show.
    glass: Characters<DOTS, PLACES>,
    is_stale: bool,
    /// The eight pins of the adapter, as last written.
    port: u8,
    /// Whether a byte comes in two halves, and the first of them while it
    /// waits for the second.
    halves: bool,
    half: Option<u8>,
    /// The 80 characters it keeps, of which the glass may show a part, and the
    /// 8 a program draws.
    text: [u8; 80],
    drawn: [u8; 64],
    /// Where the next byte goes, and whether that is among the drawn ones.
    at: u8,
    drawing: bool,
    /// Whether that moves left after each byte, and the display with it.
    backwards: bool,
    follows: bool,
    on: bool,
    cursor: bool,
    blinks: bool,
    two_lines: bool,
    /// How far the display is shifted over its text.
    shift: u8,
    /// What it is busy with, and until when.
    busy: (Busy, Time),
    /// When power came: the blinking counts from there. And when the glass
    /// was last drawn.
    since: Option<Time>,
    seen: Time,
    /// Whether the light behind it was on when its supply last looked.
    was_lit: bool,
}

impl<const COLUMNS: u8, const LINES: u8, const DOTS: usize, const PLACES: usize>
    Lcd<COLUMNS, LINES, DOTS, PLACES>
{
    /// What it takes with the light behind it on, in ohms: about 22 mA, and 42
    /// for the larger glass.
    const LIT: f64 = if LINES > 2 { 120.0 } else { 230.0 };

    /// A display with no power.
    fn off() -> Self {
        Self {
            glass: Characters {
                dots: [0; DOTS],
                places: [b' '; PLACES],
                is_lit: false,
            },
            is_stale: false,
            port: 0,
            halves: false,
            half: None,
            text: [b' '; 80],
            drawn: [0; 64],
            at: 0,
            drawing: false,
            backwards: false,
            follows: false,
            on: false,
            cursor: false,
            blinks: false,
            two_lines: false,
            shift: 0,
            busy: (Busy::Other, Time::ZERO),
            since: None,
            seen: Time::ZERO,
            // The light behind it is on from when power comes.
            was_lit: true,
        }
    }

    /// The eight rows of a character, the left dot in bit 4.
    fn rows(&self, code: u8) -> [u8; 8] {
        match code {
            0x00..=0x0f => {
                let first = usize::from(code & 7) * 8;
                std::array::from_fn(|row| self.drawn[first + row] & 0x1f)
            }
            0x20..=0x7f => {
                let columns = FONT[usize::from(code - 0x20)];
                std::array::from_fn(|row| {
                    let dot = |column: usize| (columns[column] >> row & 1) << (4 - column);
                    (0..5).map(dot).sum()
                })
            }
            // A small ring at the top left, and a place all dark.
            0xdf => [0x1c, 0x14, 0x1c, 0, 0, 0, 0, 0],
            0xff => [0x1f; 8],
            _ => [0; 8],
        }
    }

    /// Whether a code is a character this draws. Those from 0x10 to 0x1F and
    /// from 0x80 to 0xA0 are empty in the chip too.
    fn draws(code: u8) -> bool {
        matches!(code, 0x00..=0xa0 | 0xdf | 0xff)
    }

    /// How many characters a line of the text has, and the place of the
    /// text behind a place of the glass.
    fn length(&self) -> u8 {
        if self.two_lines { 40 } else { 80 }
    }

    fn behind(&self, line: u8, column: u8) -> Option<u8> {
        // To the chip there are two at most: the third line of a glass goes on
        // from where the first ends, and the fourth from the second.
        let (half, line) = (line / 2, line % 2);
        if line > 0 && !self.two_lines {
            return None;
        }
        Some(line * 40 + (half * COLUMNS + column + self.shift) % self.length())
    }

    /// Puts on the glass what it shows at `at`, if that is something else.
    fn show(&mut self, bench: &mut Bench, at: Time) {
        self.seen = at;
        let is_lit = self.since.is_some() && self.port & LIGHT != 0;
        if self.is_stale || is_lit != self.glass.is_lit {
            self.glass.is_lit = is_lit;
            if std::mem::take(&mut self.is_stale) {
                self.draw(at);
            }
            bench.show(&self.glass);
        }
        // The glass changes each time the blinking turns.
        match self.since.filter(|_| self.on && self.blinks) {
            Some(since) => {
                let turns = (at - since).as_ps() / BLINK.as_ps() + 1;
                bench.wake_at(since + Span::from_ps(turns * BLINK.as_ps()));
            }
            None => bench.sleep(),
        }
    }

    fn draw(&mut self, at: Time) {
        let mut dots = [0_u32; DOTS];
        let since = self.since.unwrap_or(at);
        let is_dark = self.blinks && (at - since).as_ps() / BLINK.as_ps() % 2 == 1;
        for place in 0..COLUMNS * LINES {
            let (line, column) = (place / COLUMNS, place % COLUMNS);
            let shown = &mut self.glass.places[usize::from(place)];
            *shown = b' ';
            let Some(behind) = self.behind(line, column).filter(|_| self.on) else {
                continue;
            };
            let code = self.text[usize::from(behind)];
            self.glass.places[usize::from(place)] = code;
            let mut rows = self.rows(code);
            if !self.drawing && behind == self.at {
                if self.cursor {
                    rows[7] = 0x1f;
                }
                if is_dark {
                    rows = [0x1f; 8];
                }
            }
            for (y, row) in (usize::from(line) * 8..).zip(rows) {
                if row == 0 {
                    continue;
                }
                // The left dot is the highest of five bits, and the lowest on
                // the glass.
                let row = u64::from(row.reverse_bits() >> 3);
                let bit = (usize::from(column) + usize::from(COLUMNS) * y) * 5;
                // Each half of it.
                #[allow(clippy::cast_possible_truncation)]
                let [low, high] = [0, 32].map(|by| (row << (bit % 32) >> by) as u32);
                dots[bit / 32] |= low;
                if high != 0 {
                    dots[bit / 32 + 1] |= high;
                }
            }
        }
        self.glass.dots = dots;
    }

    /// Moves to the next place, or to the one before: the 80 of the text go
    /// around, and so do the 64 rows a program draws. Written to, the display
    /// may move along.
    fn step(&mut self, is_written: bool) {
        let size = if self.drawing { 64 } else { 80 };
        self.at = (self.at + if self.backwards { size - 1 } else { 1 }) % size;
        if self.follows && is_written && !self.drawing {
            let length = self.length();
            self.shift = (self.shift + if self.backwards { length - 1 } else { 1 }) % length;
        }
    }

    /// A whole byte arrived, with RS up or down.
    fn byte(&mut self, at: Time, byte: u8, is_data: bool) -> Result<(), String> {
        let mut busy = Busy::Other;
        if is_data {
            if self.drawing {
                self.drawn[usize::from(self.at)] = byte;
            } else if Self::draws(byte) {
                self.text[usize::from(self.at)] = byte;
            } else {
                return Err(format!(
                    "the character {byte:#04x} of the display: of those above 0x7F only the \
                     degree sign, 0xDF, and the full block, 0xFF, are drawn"
                ));
            }
            self.step(true);
        } else {
            match byte {
                0x80.. => {
                    let at = byte & 0x7f;
                    let line = at >= 0x40 && self.two_lines;
                    let column = (at - if line { 0x40 } else { 0 }) % self.length();
                    (self.at, self.drawing) = (u8::from(line) * 40 + column, false);
                }
                0x40.. => (self.at, self.drawing) = (byte & 0x3f, true),
                0x20.. => {
                    if byte & 0x0c == 0x04 {
                        return Err("the display with characters of 5 × 10 dots".into());
                    }
                    (self.halves, self.two_lines) = (byte & 0x10 == 0, byte & 0x08 != 0);
                    self.half = None;
                }
                0x10.. => {
                    let length = self.length();
                    let left = byte & 0x04 == 0;
                    if byte & 0x08 == 0 {
                        // The cursor alone.
                        let backwards = std::mem::replace(&mut self.backwards, left);
                        self.step(false);
                        self.backwards = backwards;
                    } else {
                        // The text moves left as the window goes right.
                        self.shift = (self.shift + if left { 1 } else { length - 1 }) % length;
                    }
                }
                0x08.. => {
                    self.on = byte & 0x04 != 0;
                    self.cursor = byte & 0x02 != 0;
                    self.blinks = byte & 0x01 != 0;
                }
                0x04.. => (self.backwards, self.follows) = (byte & 0x02 == 0, byte & 0x01 != 0),
                0x02.. => {
                    (self.at, self.drawing, self.shift) = (0, false, 0);
                    busy = Busy::Clearing;
                }
                0x01 => {
                    self.text = [b' '; 80];
                    (self.at, self.drawing, self.shift) = (0, false, 0);
                    self.backwards = false;
                    busy = Busy::Clearing;
                }
                0x00 => {}
            }
        }
        self.busy = (busy, at + busy.lasts());
        self.is_stale = true;
        Ok(())
    }

    /// The address, in the numbers the chip gives it: the second line starts
    /// at 0x40.
    fn address(&self) -> u8 {
        if self.drawing || !self.two_lines {
            self.at
        } else {
            self.at / 40 * 0x40 + self.at % 40
        }
    }

    /// What the display puts on the data bus when it is read.
    fn answer(&self, at: Time, is_data: bool) -> u8 {
        if !is_data {
            return u8::from(at < self.busy.1) << 7 | self.address();
        }
        if self.drawing {
            self.drawn[usize::from(self.at)]
        } else {
            self.text[usize::from(self.at)]
        }
    }

    /// E fell, with `port` on the pins of the adapter.
    fn pulse(&mut self, at: Time, port: u8) -> Result<(), String> {
        let is_data = port & RS != 0;
        if port & RW != 0 {
            // A read: of a byte in halves, the address moves after the second.
            let second = self.halves && self.half.take().is_some();
            if self.halves && !second {
                self.half = Some(0);
            } else if is_data {
                self.step(false);
                self.is_stale = true;
                self.busy = (Busy::Other, at + Busy::Other.lasts());
            }
            return Ok(());
        }
        if at < self.busy.1 {
            return Err(format!(
                "the display written to while it is busy {}",
                self.busy.0.says()
            ));
        }
        let half = port >> 4;
        let byte = match (self.halves, self.half.take()) {
            // The four lines not connected read as ones.
            (false, _) => half << 4 | 0x0f,
            (true, None) => {
                self.half = Some(half);
                return Ok(());
            }
            (true, Some(first)) => first << 4 | half,
        };
        self.byte(at, byte, is_data)
    }
}

impl<const COLUMNS: u8, const LINES: u8, const DOTS: usize, const PLACES: usize> Part
    for Lcd<COLUMNS, LINES, DOTS, PLACES>
{
    fn new(_: &mut Bench) -> Self {
        Self::off()
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        *self = Self {
            was_lit: self.was_lit,
            is_stale: true,
            ..Self::off()
        };
        if is_fed {
            // The pins of the adapter start high: the backlight is on.
            self.port = 0xff;
            self.since = Some(at);
            self.busy = (Busy::Starting, at + Busy::Starting.lasts());
        }
        self.show(bench, at);
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        let before = std::mem::replace(&mut self.port, byte);
        if before & E != 0
            && byte & E == 0
            && let Err(why) = self.pulse(at, before)
        {
            bench.refuse(&why);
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
        let answer = self.answer(at, self.port & RS != 0);
        let half = match (self.halves, self.half) {
            (true, Some(_)) => answer & 0x0f,
            _ => answer >> 4,
        };
        self.port & (half << 4 | 0x0f)
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.is_stale = true;
        self.show(bench, at);
    }

    fn pass(&mut self, bench: &mut Bench, _: Span, _: f64) {
        let is_lit = self.glass.is_lit;
        if is_lit != std::mem::replace(&mut self.was_lit, is_lit) {
            bench.resists(0, if is_lit { Self::LIT } else { DARK });
        }
    }
}
