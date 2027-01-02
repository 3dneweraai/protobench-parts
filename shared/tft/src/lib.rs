//! What the colour displays of the kits on an SPI bus do alike. An ST7735S
//! drives the small ones and an ILI9341 those from 2.4 inches on, and both are
//! told the same things.
//!
//! The chip keeps the color of each dot. Besides the bus it has a leg, A0 on
//! some boards and DC on others, that says whether a byte is a command or what
//! goes with one, and one that resets it. A program wakes it, says how many
//! bits a color has and which way up the picture is, turns the glass on, and
//! then sends windows: from where to where, and the color of each dot.
//!
//! Its light is behind the glass and has a leg of its own. Off, or asleep, the
//! glass lets all of it through: the white screen everybody sees first. What
//! its memory holds as power comes is noise, as on the real one.
//!
//! A color of 18 bits is kept in 16: the lowest of red and of blue are lost.
//! How it makes its voltages, how often it draws and how it bends its colors
//! are taken and change nothing. Showing a part of the glass and scrolling it
//! are not simulated: the run stops there and says so. Nor does it answer what
//! it is asked.

use protobench_part::{Bench, Looks, Picture, Span, Time};

/// What one chip and its glass have that another has not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chip {
    /// Dots from side to side, held as its board names its legs.
    pub across: u16,
    /// Dots from top to bottom.
    pub down: u16,
    /// Whether the first row of its memory is at the top of the glass.
    pub begins_at_the_top: bool,
    /// Whether the glass has the blue of each dot where the red is said to be,
    /// so that a library has to say blue comes first.
    pub is_blue_first: bool,
    /// Whether a color can have 12 bits.
    pub has_12_bits: bool,
}

/// Its commands, by their names.
const NOP: u8 = 0x00;
const SWRESET: u8 = 0x01;
const SLPIN: u8 = 0x10;
const SLPOUT: u8 = 0x11;
const PTLON: u8 = 0x12;
const INVOFF: u8 = 0x20;
const INVON: u8 = 0x21;
const DISPOFF: u8 = 0x28;
const DISPON: u8 = 0x29;
const CASET: u8 = 0x2a;
const RASET: u8 = 0x2b;
const RAMWR: u8 = 0x2c;
const MADCTL: u8 = 0x36;
const VSCSAD: u8 = 0x37;
const IDMOFF: u8 = 0x38;
const IDMON: u8 = 0x39;
const COLMOD: u8 = 0x3a;

/// In what goes with `MADCTL`: rows from the other end, columns from the other
/// end, the one for the other, and blue first.
const MY: u8 = 0x80;
const MX: u8 = 0x40;
const MV: u8 = 0x20;
const BGR: u8 = 0x08;

/// The shortest low on its reset that resets it.
const PULSE: Span = Span::from_us(10);
/// How long it hears nothing after it was reset or woken, and after it was
/// reset awake.
const SHORT: Span = Span::from_ms(5);
const LONG: Span = Span::from_ms(120);

/// Where current begins to go through the light behind the glass, and where it
/// has all it is made for, in volts.
const DARK: f64 = 2.8;
const BRIGHT: f64 = 3.3;
/// What an eye makes one of, in seconds: a light a program dims goes on and off
/// faster than that.
const EYE: f64 = 0.01;

/// How many dots of noise are drawn by lot. No glass has rows that go a whole
/// number of times in it, which would be seen as columns.
const LOT: usize = 2039;

/// The display, but for its legs.
#[derive(Debug)]
pub struct Tft {
    chip: Chip,
    picture: Picture,
    looks: Looks,
    /// How much light there is of all it is made for, from 0 to 1.
    light: f64,
    /// Since when its reset is low; `None` while it is high.
    held: Option<Time>,
    /// Until when it hears nothing, busy with what it was told.
    deaf: Time,
    asleep: bool,
    /// Whether it was told to show its memory.
    is_on: bool,
    /// The last command, and what came with it so far.
    command: u8,
    args: [u8; 4],
    count: usize,
    /// Which way it goes through its memory, and the bits of a color.
    turns: u8,
    depth: u8,
    /// The window, across and down, and where in it the next dot goes.
    across: [u16; 2],
    down: [u16; 2],
    x: u16,
    y: u16,
}

impl Tft {
    /// One with no power.
    #[must_use]
    pub fn new(chip: Chip) -> Self {
        Self {
            picture: Picture::new(chip.across.into(), chip.down.into()),
            looks: Looks::default(),
            light: 0.0,
            held: Some(Time::ZERO),
            deaf: Time::ZERO,
            asleep: true,
            is_on: false,
            command: NOP,
            args: [0; 4],
            count: 0,
            turns: 0,
            depth: 6,
            across: [0, chip.across - 1],
            down: [0, chip.down - 1],
            x: 0,
            y: 0,
            chip,
        }
    }

    /// Its power came or went, with its reset high or low.
    pub fn fed(&mut self, bench: &mut Bench, at: Time, is_let_go: bool) {
        self.asleep = true;
        self.restart(Time::ZERO);
        self.deaf = Time::ZERO;
        self.held = (!is_let_go).then_some(at);
        self.picture_of_noise();
        bench.hangs(&self.picture);
    }

    /// What its memory holds as power comes, the same each time. A part has so
    /// many instructions for a millisecond, and power may come more than once in
    /// one: only the first dots are drawn by lot, and the rest are copies.
    fn picture_of_noise(&mut self) {
        let dots = self.picture.dots();
        let mut done = LOT.min(dots.len());
        let mut noise = 0x2545_f491_u32;
        for dot in &mut dots[..done] {
            noise ^= noise << 13;
            noise ^= noise >> 17;
            noise ^= noise << 5;
            let [.., high, low] = noise.to_le_bytes();
            *dot = u16::from_le_bytes([low, high]);
        }
        while done < dots.len() {
            let more = done.min(dots.len() - done);
            dots.copy_within(..more, done);
            done += more;
        }
    }

    /// Its reset is low, or is not.
    pub fn held(&mut self, at: Time, is_held: bool) {
        if is_held {
            self.held = self.held.or(Some(at));
        } else if let Some(since) = self.held.take()
            && at - since >= PULSE
        {
            self.restart(at);
        }
    }

    /// The light behind the glass, straight on a leg that had so many volts for
    /// so long.
    pub fn lights(&mut self, bench: &mut Bench, span: Span, volts: f64) {
        let goal = ((volts - DARK) / (BRIGHT - DARK)).clamp(0.0, 1.0);
        self.shines(bench, span, goal);
    }

    /// The light behind the glass, which had this share of what it is made for,
    /// from 0 to 1, for so long.
    pub fn shines(&mut self, bench: &mut Bench, span: Span, goal: f64) {
        let share = (span.as_secs_f64() / EYE).min(1.0);
        self.light += (goal - self.light) * share;
        // Half of the light is more than half as bright to an eye.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let light = (self.light.sqrt() * 256.0 + 0.5) as u16;
        self.picture.lights(light);
        bench.hangs(&self.picture);
    }

    /// A byte came on the bus: a command, or what goes with one.
    pub fn take(&mut self, bench: &mut Bench, at: Time, byte: u8, is_data: bool) {
        if self.held.is_some() || at < self.deaf {
            // Neither the command nor what goes with it.
            self.command = NOP;
        } else if !is_data {
            self.order(bench, at, byte);
        } else if self.command == RAMWR {
            self.paint(byte);
        } else {
            self.with(bench, byte);
        }
    }

    /// As after a reset: all as it came but the memory.
    fn restart(&mut self, at: Time) {
        self.deaf = at + if self.asleep { SHORT } else { LONG };
        (self.asleep, self.is_on) = (true, false);
        (self.command, self.count) = (NOP, 0);
        (self.turns, self.depth) = (0, 6);
        self.across = [0, self.chip.across - 1];
        self.down = [0, self.chip.down - 1];
        (self.x, self.y) = (0, 0);
        self.looks = Looks {
            is_swapped: self.chip.is_blue_first,
            ..Looks::default()
        };
        self.picture.looks(self.looks);
    }

    fn order(&mut self, bench: &mut Bench, at: Time, command: u8) {
        (self.command, self.count) = (command, 0);
        match command {
            SWRESET => self.restart(at),
            SLPIN | SLPOUT => {
                self.asleep = command == SLPIN;
                self.deaf = at + SHORT;
            }
            INVOFF | INVON => self.looks.is_opposite = command == INVON,
            IDMOFF | IDMON => self.looks.is_coarse = command == IDMON,
            DISPOFF | DISPON => self.is_on = command == DISPON,
            RAMWR => (self.x, self.y) = (self.across[0], self.down[0]),
            PTLON => bench.refuse("a colour display asked to show a part of its glass"),
            _ => {}
        }
        self.looks.is_on = self.is_on && !self.asleep;
        self.picture.looks(self.looks);
    }

    /// A byte that goes with the last command.
    fn with(&mut self, bench: &mut Bench, byte: u8) {
        let Some(arg) = self.args.get_mut(self.count) else {
            return;
        };
        *arg = byte;
        self.count += 1;
        match (self.command, self.count) {
            (MADCTL, 1) => {
                self.turns = byte;
                self.looks.is_swapped = (byte & BGR != 0) != self.chip.is_blue_first;
                self.picture.looks(self.looks);
            }
            // Libraries put it where it already is as they start.
            (VSCSAD, _) if byte != 0 => bench.refuse("a colour display asked to scroll its glass"),
            (COLMOD, 1) => {
                self.depth = match byte & 7 {
                    3 if !self.chip.has_12_bits => 0,
                    depth => depth,
                };
            }
            (CASET | RASET, 4) => {
                let [a, b, c, d] = self.args;
                let ends = [[a, b], [c, d]].map(u16::from_be_bytes);
                // One that ends before it starts is none.
                if ends[0] <= ends[1] {
                    if self.command == CASET {
                        self.across = ends;
                    } else {
                        self.down = ends;
                    }
                }
            }
            _ => {}
        }
    }

    /// A byte of the colors of the dots.
    fn paint(&mut self, byte: u8) {
        self.args[self.count & 3] = byte;
        self.count += 1;
        let [a, b, c, _] = self.args.map(u16::from);
        // Four bits as five and as six: the chip repeats the first ones after
        // the last.
        let five = |bits: u16| bits << 1 | bits >> 3;
        let six = |bits: u16| bits << 2 | bits >> 2;
        let dot = |red: u16, green: u16, blue: u16| five(red) << 11 | six(green) << 5 | five(blue);
        match (self.depth, self.count) {
            (5, 2) => {
                self.count = 0;
                self.put(a << 8 | b);
            }
            (6, 3) => {
                self.count = 0;
                self.put(a >> 3 << 11 | b >> 2 << 5 | c >> 3);
            }
            // Two dots in three bytes.
            (3, 2) => self.put(dot(a >> 4, a & 15, b >> 4)),
            (3, 3) => {
                self.count = 0;
                self.put(dot(b & 15, c >> 4, c & 15));
            }
            (3 | 5 | 6, _) => {}
            // It has no such colors.
            _ => self.count = 0,
        }
    }

    /// The color of the next dot of the window, which begins again after its
    /// last.
    fn put(&mut self, color: u16) {
        let is_turned = self.turns & MV != 0;
        let (column, row) = if is_turned {
            (self.y, self.x)
        } else {
            (self.x, self.y)
        };
        let Chip { across, down, .. } = self.chip;
        // What falls out of the memory is lost.
        if column < across && row < down {
            // Its board holds the glass with the first column of the memory on
            // the right, and the first row where the chip has it.
            let x = if self.turns & MX != 0 {
                column
            } else {
                across - 1 - column
            };
            let y = if (self.turns & MY != 0) == self.chip.begins_at_the_top {
                down - 1 - row
            } else {
                row
            };
            let at = usize::from(x) + usize::from(across) * usize::from(y);
            self.picture.dots()[at] = color;
        }
        if self.x < self.across[1] {
            self.x += 1;
            return;
        }
        self.x = self.across[0];
        self.y = if self.y < self.down[1] {
            self.y + 1
        } else {
            self.down[0]
        };
    }
}

#[cfg(test)]
mod tests;
