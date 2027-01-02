//! What there is of a part to look at or to listen to.

use crate::Time;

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

/// `characters`: a glass of two lines of 16 characters, of 5 by 8 dots, or of
/// what the `size` in the `part.json` says. `DOTS` is how many words its dots
/// take, 40 to a character, and `PLACES` how many characters it has: both are
/// rounded up, to a whole word and to four.
#[derive(Debug, Clone)]
pub struct Characters<const DOTS: usize = 40, const PLACES: usize = 32> {
    /// The dots, a bit each: `x + y × 5 × characters in a line`, counting from
    /// the lowest bit of the first word, is the one `x` from the left and `y`
    /// from the top. Set where it is dark.
    pub dots: [u32; DOTS],
    /// The character in each place, line after line, by its code in the
    /// display.
    pub places: [u8; PLACES],
    /// Whether the light behind it is on.
    pub is_lit: bool,
}

impl<const DOTS: usize, const PLACES: usize> Shows for Characters<DOTS, PLACES> {
    fn write(&self, to: &mut [u8]) {
        let mut at = 0;
        for word in self.dots {
            put(to, &mut at, &word.to_le_bytes());
        }
        put(to, &mut at, &self.places);
        put(to, &mut at, &[u8::from(self.is_lit)]);
    }
}

/// `dots`: a glass of 128 by 64 dots that shine, or of the first of them that
/// the `size` in the `part.json` says.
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
