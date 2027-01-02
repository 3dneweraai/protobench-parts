//! An HD44780, which drives a glass of two lines of sixteen characters: what
//! the displays that have one do alike, whatever its pins are wired to.
//!
//! It takes what is on its data bus each time E falls: a byte, or half of one
//! at a time on the upper four of its eight lines.
//!
//! The dots of each character are drawn after the usual font of 5 × 7 that
//! these displays have; they were not read out of a chip. The katakana and
//! most symbols above 0x7F are not drawn at all, and writing one stops the
//! run, as does talking to the display while it is still busy.

mod font;

use protobench_part::{Bench, Characters, Span, Time};

use font::FONT;

/// Dots across the glass: 16 characters of 5.
const ACROSS: usize = 80;
/// How long a blinking cursor is dark, and then not.
const BLINK: Span = Span::from_us(409_600);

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

/// The chip and its glass.
// Each is a setting of the display that is on or off by itself.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug)]
pub struct Hd44780 {
    /// What is on its glass, and whether that is not what it should show.
    glass: Characters,
    is_stale: bool,
    /// Whether the glass has the voltage that turns its dots dark.
    is_seen: bool,
    /// Whether a byte comes in two halves, and the first of them while it
    /// waits for the second.
    halves: bool,
    half: Option<u8>,
    /// The 80 characters it keeps, of which 32 show, and the 8 a program
    /// draws.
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
}

impl Hd44780 {
    /// One with no power.
    #[must_use]
    pub fn off() -> Self {
        Self {
            glass: Characters {
                dots: [0; 40],
                places: [b' '; 32],
                is_lit: false,
            },
            is_stale: false,
            is_seen: true,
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
        }
    }

    /// One whose power just came.
    #[must_use]
    pub fn fed(at: Time) -> Self {
        Self {
            since: Some(at),
            busy: (Busy::Starting, at + Busy::Starting.lasts()),
            is_stale: true,
            ..Self::off()
        }
    }

    /// One whose power came long enough ago for it to have started.
    #[must_use]
    pub fn started(at: Time) -> Self {
        Self {
            busy: (Busy::Starting, at),
            ..Self::fed(at)
        }
    }

    /// Whether the light behind the glass is on.
    #[must_use]
    pub fn is_lit(&self) -> bool {
        self.glass.is_lit
    }

    /// Says whether the glass has the voltage that turns its dots dark.
    pub fn is_seen(&mut self, is_seen: bool) {
        self.is_stale |= is_seen != std::mem::replace(&mut self.is_seen, is_seen);
    }

    /// Whether it drives its data bus by halves, on the upper four lines.
    #[must_use]
    pub fn by_halves(&self) -> bool {
        self.halves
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
        if line > 0 && !self.two_lines {
            return None;
        }
        Some(line * 40 + (column + self.shift) % self.length())
    }

    /// Puts on the glass what it shows at `at`, if that is something else.
    pub fn show(&mut self, bench: &mut Bench, at: Time, is_lit: bool) {
        self.seen = at;
        let is_lit = self.since.is_some() && is_lit;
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

    /// The blinking turned.
    pub fn turn(&mut self) {
        self.is_stale = true;
    }

    fn draw(&mut self, at: Time) {
        let mut dots = [0_u32; 40];
        let since = self.since.unwrap_or(at);
        let is_dark = self.blinks && (at - since).as_ps() / BLINK.as_ps() % 2 == 1;
        for place in 0..32_u8 {
            let (line, column) = (place / 16, place % 16);
            let shown = &mut self.glass.places[usize::from(place)];
            *shown = b' ';
            let Some(behind) = self
                .behind(line, column)
                .filter(|_| self.on && self.is_seen)
            else {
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
                let bit = usize::from(column) * 5 + ACROSS * y;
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

    /// What it puts on the data bus when it is read, with RS up or down. By
    /// halves, each is on the upper lines.
    #[must_use]
    pub fn answer(&self, at: Time, is_data: bool) -> u8 {
        let answer = match (is_data, self.drawing) {
            (false, _) => u8::from(at < self.busy.1) << 7 | self.address(),
            (true, true) => self.drawn[usize::from(self.at)],
            (true, false) => self.text[usize::from(self.at)],
        };
        if self.halves && self.half.is_some() {
            answer << 4
        } else {
            answer
        }
    }

    /// E fell after a read, with RS up or down.
    pub fn was_read(&mut self, at: Time, is_data: bool) {
        // Of a byte in halves, the address moves after the second.
        let second = self.halves && self.half.take().is_some();
        if self.halves && !second {
            self.half = Some(0);
        } else if is_data {
            self.step(false);
            self.is_stale = true;
            self.busy = (Busy::Other, at + Busy::Other.lasts());
        }
    }

    /// E fell with these on the data bus, and RS up or down.
    ///
    /// # Errors
    ///
    /// What is asked of it that is not simulated, or comes too soon.
    pub fn write(&mut self, at: Time, bus: u8, is_data: bool) -> Result<(), String> {
        if at < self.busy.1 {
            return Err(format!(
                "the display written to while it is busy {}",
                self.busy.0.says()
            ));
        }
        let half = bus >> 4;
        let byte = match (self.halves, self.half.take()) {
            (false, _) => bus,
            (true, None) => {
                self.half = Some(half);
                return Ok(());
            }
            (true, Some(first)) => first << 4 | half,
        };
        self.byte(at, byte, is_data)
    }
}
