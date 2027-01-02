//! What there is of a part to look at or to listen to.

use crate::{Time, bench::address};

/// Something the bench knows how to draw, to sound or to tell of: the `shows`
/// of the `code` of a `part.json`.
pub trait Shows {
    #[doc(hidden)]
    fn write(&self, to: &mut [u8]);
}

fn put(to: &mut [u8], at: &mut usize, bytes: &[u8]) {
    to[*at..*at + bytes.len()].copy_from_slice(bytes);
    *at += bytes.len();
}

/// `characters`: a glass of two lines of 16 characters, of 5 by 8 dots.
#[derive(Debug, Clone)]
pub struct Characters {
    /// The dots, a bit each: `x + 80 × y`, counting from the lowest bit of the
    /// first word, is the one `x` from the left and `y` from the top. Set where
    /// it is dark.
    pub dots: [u32; 40],
    /// The character in each place, line after line, by its code in the
    /// display.
    pub places: [u8; 32],
    /// Whether the light behind it is on.
    pub is_lit: bool,
}

impl Shows for Characters {
    fn write(&self, to: &mut [u8]) {
        let mut at = 0;
        for word in self.dots {
            put(to, &mut at, &word.to_le_bytes());
        }
        put(to, &mut at, &self.places);
        put(to, &mut at, &[u8::from(self.is_lit)]);
    }
}

/// `dots`: a glass of 128 by 64 dots that shine.
#[derive(Debug, Clone)]
pub struct Dots {
    /// The dots, a bit each: `x + 128 × y`, counting from the lowest bit of the
    /// first word. Set where it shines.
    pub lit: [u32; 256],
    /// How bright they are, from 1 to 256; 0 while the glass is off.
    pub bright: u32,
}

impl Shows for Dots {
    fn write(&self, to: &mut [u8]) {
        let mut at = 0;
        for word in self.lit {
            put(to, &mut at, &word.to_le_bytes());
        }
        put(to, &mut at, &self.bright.to_le_bytes());
    }
}

/// `lights`: eight lights of any color.
#[derive(Debug, Clone, Default)]
pub struct Lights {
    /// The red, the green and the blue of each.
    pub colors: [[u8; 3]; 8],
    /// How many times they were told to show what they were sent.
    pub shows: u32,
    /// How many pulses were no bit by the datasheet, and how long the last of
    /// them was, in nanoseconds.
    pub strays: u32,
    /// See [`Lights::strays`].
    pub stray: u32,
}

impl Shows for Lights {
    fn write(&self, to: &mut [u8]) {
        let mut at = 0;
        for [red, green, blue] in self.colors {
            put(to, &mut at, &[blue, green, red, 0]);
        }
        for count in [self.shows, self.strays, self.stray] {
            put(to, &mut at, &count.to_le_bytes());
        }
    }
}

/// `tone`: the note a buzzer is given.
#[derive(Debug, Clone, Default)]
pub struct Tone {
    /// How many times the voltage across it went up.
    pub rises: u64,
    /// When it last did.
    pub last: Time,
    /// How long after the time before, in picoseconds.
    pub period: u64,
    /// By how much it went up, in millivolts.
    pub swing: u32,
}

impl Shows for Tone {
    fn write(&self, to: &mut [u8]) {
        let mut at = 0;
        for one in [self.rises, self.last.as_ps(), self.period] {
            put(to, &mut at, &one.to_le_bytes());
        }
        put(to, &mut at, &self.swing.to_le_bytes());
    }
}

/// `asked`: how it went for who asked it something.
#[derive(Debug, Clone, Default)]
pub struct Asked {
    /// How many times it answered.
    pub answered: u32,
    /// How many times what was meant as a question was too short.
    pub too_short: u32,
    /// How many times it was asked before it woke.
    pub too_soon: u32,
}

impl Shows for Asked {
    fn write(&self, to: &mut [u8]) {
        let mut at = 0;
        for count in [self.answered, self.too_short, self.too_soon] {
            put(to, &mut at, &count.to_le_bytes());
        }
    }
}

/// `knob`: a knob that clicks into place as it turns, 20 times around.
#[derive(Debug, Clone, Default)]
pub struct Knob {
    /// Where it is, in quarters of a click, clockwise.
    pub quarters: i64,
    /// The click a hand is taking it to.
    pub told: i64,
    /// For how long it did not move, in picoseconds.
    pub waited: u64,
}

impl Shows for Knob {
    fn write(&self, to: &mut [u8]) {
        let mut at = 0;
        put(to, &mut at, &self.quarters.to_le_bytes());
        put(to, &mut at, &self.told.to_le_bytes());
        put(to, &mut at, &self.waited.to_le_bytes());
    }
}

/// `steps`: how the steps of a motor go.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Steps {
    /// How many it was told to take and did not, less than none when it was to
    /// go backwards.
    pub lost: f64,
    /// Whether coils of it that undo each other are on together.
    pub is_clashing: bool,
}

impl Shows for Steps {
    fn write(&self, to: &mut [u8]) {
        let mut at = 0;
        put(to, &mut at, &self.lost.to_le_bytes());
        put(to, &mut at, &u32::from(self.is_clashing).to_le_bytes());
    }
}

/// `hours`: the time a clock keeps.
#[derive(Debug, Clone, Default)]
pub struct Hours {
    /// What it shows, in seconds since 2000. None while it stands still.
    pub at: Option<f64>,
    /// How often it was read.
    pub asked: Asked,
}

impl Shows for Hours {
    fn write(&self, to: &mut [u8]) {
        let mut at = 0;
        put(to, &mut at, &self.at.unwrap_or(-1.0).to_le_bytes());
        self.asked.write(&mut to[at..]);
    }
}

/// `picture`: a glass of dots of any color with a light behind it. The part
/// keeps it, and paints on it: see [`Bench::hangs`](crate::Bench::hangs).
#[derive(Debug, Clone)]
pub struct Picture {
    /// How bright the light is and how the dots are shown, a `u32` each, and
    /// then the dots. It does not move, wherever the part does.
    words: Box<[u16]>,
}

/// How the dots of a [`Picture`] are shown, without one of them being painted
/// again.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Looks {
    /// Whether they are: if not, the glass lets all of the light through.
    pub is_on: bool,
    /// Each color as its opposite.
    pub is_opposite: bool,
    /// Red and blue in each other's place.
    pub is_swapped: bool,
    /// All or nothing of each of the three.
    pub is_coarse: bool,
}

impl Picture {
    const BEFORE: usize = 4;

    /// One of so many dots, in the dark.
    #[must_use]
    pub fn new(across: usize, down: usize) -> Self {
        Self {
            words: vec![0; Self::BEFORE + across * down].into(),
        }
    }

    /// How bright the light behind it is, from 0 to 256.
    pub fn lights(&mut self, light: u16) {
        self.words[0] = light;
    }

    /// How its dots are shown from now on.
    pub fn looks(&mut self, looks: Looks) {
        let bits = [
            looks.is_on,
            looks.is_opposite,
            looks.is_swapped,
            looks.is_coarse,
        ];
        let bits = bits.into_iter().enumerate();
        self.words[2] = bits.map(|(n, is_set)| u16::from(is_set) << n).sum();
    }

    /// The dots, row after row from the top left: five bits of red, six of
    /// green and five of blue.
    pub fn dots(&mut self) -> &mut [u16] {
        &mut self.words[Self::BEFORE..]
    }

    pub(crate) fn address(&self) -> i32 {
        address(&self.words[0])
    }
}
