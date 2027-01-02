//! What a part can ask of the bench and tell it.

use crate::{Part, Picture, Shows, Span, Time};

/// A leg of the part, by its place in `part.json`, counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Leg(pub usize);

/// What a contact that is closed resists, in ohms, and one that is open.
pub const CLOSED: f64 = 0.1;
/// See [`CLOSED`].
pub const OPEN: f64 = 1e10;

const LEGS: usize = 40;
const BRANCHES: usize = 64;
/// The most pulses told in one call.
const PULSES: usize = 512;
/// The most bytes there are to what a part shows, a display of dots.
const SHOWN: usize = 257 * 4;

#[repr(C)]
#[derive(Clone, Copy)]
struct Pull {
    to: i32,
    _pad: i32,
    plus: f64,
    ohms: f64,
}

/// The most voltages a part hears leave where they are nothing to it.
const LEAVES: usize = 8;

/// What one of them is at, and from where to where it is nothing.
#[repr(C)]
#[derive(Clone, Copy)]
struct Leave {
    is: f64,
    from: f64,
    to: f64,
}

/// The memory both sides talk by, as `docs/part-packages.md` of Protobench
/// lays it out.
#[doc(hidden)]
#[repr(C, align(8))]
pub struct Block {
    volts: [f64; LEGS],
    settings: [f64; 8],
    chosen: [i32; 4],
    levels: u64,
    wakes: i64,
    moves: [f64; 3],
    driven: u64,
    resists: u64,
    pulls: [Pull; LEGS],
    ohms: [f64; BRANCHES],
    shown_at: i32,
    shows: u32,
    why_at: i32,
    why_long: i32,
    pulses_at: i32,
    pulses_most: i32,
    leaves: [Leave; LEAVES],
}

/// The bench, as a part sees it.
pub struct Bench {
    block: Block,
    shown: [u8; SHOWN],
}

impl Bench {
    #[allow(clippy::new_without_default)]
    #[doc(hidden)]
    #[must_use]
    pub const fn new() -> Self {
        let pull = Pull {
            to: 0,
            _pad: 0,
            plus: 0.0,
            ohms: 0.0,
        };
        let leave = Leave {
            is: 0.0,
            from: 0.0,
            to: 0.0,
        };
        Self {
            block: Block {
                volts: [0.0; LEGS],
                settings: [0.0; 8],
                chosen: [0; 4],
                levels: 0,
                wakes: 0,
                moves: [0.0; 3],
                driven: 0,
                resists: 0,
                pulls: [pull; LEGS],
                ohms: [0.0; BRANCHES],
                shown_at: 0,
                shows: 0,
                why_at: 0,
                why_long: 0,
                pulses_at: 0,
                pulses_most: 0,
                leaves: [leave; LEAVES],
            },
            shown: [0; SHOWN],
        }
    }

    /// What one of its `settings` is at, by its place, from 0. One that is on
    /// or off is 1 or 0.
    #[must_use]
    pub fn setting(&self, which: usize) -> f64 {
        self.block.settings[which]
    }

    /// Which of one of its `choices` is made, both by their places, from 0.
    #[allow(clippy::cast_sign_loss)]
    #[must_use]
    pub fn chosen(&self, which: usize) -> usize {
        self.block.chosen[which] as usize
    }

    /// The voltage of a leg. One that nothing holds is at 0.
    #[must_use]
    pub fn volts(&self, leg: Leg) -> f64 {
        self.block.volts[leg.0]
    }

    /// Whether a leg it hears the `level` of is high.
    #[must_use]
    pub fn is_high(&self, leg: Leg) -> bool {
        self.block.levels >> leg.0 & 1 == 1
    }

    /// From where to where a voltage is nothing to the part, from now on, by its
    /// place among the `leaves` it hears, from 0. Once it is anywhere else the
    /// part is woken, with [`Part::wake`]. Until this is told, that is at
    /// 0 alone. The bench looks at it by itself: what fills a capacitor moves a
    /// leg thousands of times a millisecond, and this is for that to cost the
    /// part nothing.
    pub fn leaves(&mut self, which: usize, from: f64, to: f64) {
        let leave = &mut self.block.leaves[which];
        (leave.from, leave.to) = (from, to);
    }

    /// What one of the voltages it hears leave is at, by its place among them,
    /// from 0.
    #[must_use]
    pub fn stands_at(&self, which: usize) -> f64 {
        self.block.leaves[which].is
    }

    /// Pulls a leg to another, by so many ohms, from now until it is told
    /// something else. Where the other goes, it goes.
    pub fn pull(&mut self, leg: Leg, to: Leg, ohms: f64) {
        self.pull_above(leg, to, 0.0, ohms);
    }

    /// Pulls a leg to so many volts above another.
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    pub fn pull_above(&mut self, leg: Leg, to: Leg, volts: f64, ohms: f64) {
        self.does(leg, to.0 as i32 + 1, volts, ohms);
    }

    /// Lets go of a leg.
    pub fn let_go(&mut self, leg: Leg) {
        self.does(leg, 0, 0.0, 0.0);
    }

    #[allow(clippy::float_cmp)]
    fn does(&mut self, leg: Leg, to: i32, plus: f64, ohms: f64) {
        let pull = &mut self.block.pulls[leg.0];
        if (pull.to, pull.plus, pull.ohms) == (to, plus, ohms) {
            return;
        }
        (pull.to, pull.plus, pull.ohms) = (to, plus, ohms);
        self.block.driven |= 1 << leg.0;
    }

    /// Asks to be called at a time, once. The last asked for is the one that
    /// counts; [`Part::wake`] that asks for none is not called again.
    #[allow(clippy::cast_possible_wrap)]
    pub fn wake_at(&mut self, at: Time) {
        self.block.wakes = at.as_ps() as i64;
    }

    /// Asks not to be called after all.
    pub fn sleep(&mut self) {
        self.block.wakes = -1;
    }

    /// What one of its branches resists from now on, by its place in
    /// `part.json`, from 0. To be told in [`Part::pass`]. Each time costs the
    /// bench a look at the whole circuit, so not for a hair of a change.
    pub fn resists(&mut self, branch: usize, ohms: f64) {
        self.block.ohms[branch] = ohms;
        self.block.resists |= 1 << branch;
    }

    /// Where what turns in it is, in degrees, clockwise.
    pub fn turns_to(&mut self, degrees: f64) {
        self.block.moves[0] = degrees;
    }

    /// How fast it turns, from 0, stopped, to 1.
    pub fn spins_at(&mut self, speed: f64) {
        self.block.moves[1] = speed;
    }

    /// Whether what a coil pulls in it is pulled.
    pub fn is_pulled(&mut self, is_pulled: bool) {
        self.block.moves[2] = f64::from(u8::from(is_pulled));
    }

    /// What there is to look at or to listen to now, by what the `shows` of
    /// its `code` says.
    pub fn show(&mut self, shows: &impl Shows) {
        shows.write(&mut self.shown);
        self.block.shown_at = address(&self.shown);
        // Never 0 again: that is for what was never shown.
        self.block.shows = self.block.shows.wrapping_add(1).max(1);
    }

    /// The picture there is to look at from now on. It stays where the part
    /// keeps it, and is looked at there: every dot that is painted afterwards
    /// is seen, and to tell the same again changes nothing.
    pub fn hangs(&mut self, picture: &Picture) {
        let at = picture.address();
        if self.block.shown_at != at {
            self.block.shown_at = at;
            self.block.shows = self.block.shows.wrapping_add(1).max(1);
        }
    }

    /// Stops the run and says why: for what the part is asked and this does
    /// not simulate. Better that than something that is not so.
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    pub fn refuse(&mut self, why: &str) {
        let why = why.as_bytes();
        let long = why.len().min(SHOWN);
        self.shown[..long].copy_from_slice(&why[..long]);
        self.block.why_at = address(&self.shown);
        self.block.why_long = long as i32;
    }
}

/// Where something is in the memory of the module.
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
pub(crate) fn address<T>(of: &T) -> i32 {
    std::ptr::from_ref(of) as usize as i32
}

/// A part and its bench, for as long as the module runs.
#[doc(hidden)]
pub struct Running<P> {
    bench: Bench,
    pulses: [u64; PULSES],
    part: Option<P>,
}

impl<P: Part> Running<P> {
    #[allow(clippy::new_without_default)]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bench: Bench::new(),
            pulses: [0; PULSES],
            part: None,
        }
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    pub fn block(&mut self) -> i32 {
        self.bench.block.pulses_at = address(&self.pulses);
        self.bench.block.pulses_most = PULSES as i32;
        address(&self.bench.block)
    }

    pub fn set(&mut self) {
        if let Some(part) = &mut self.part {
            part.set(&mut self.bench);
        } else {
            self.bench.sleep();
            self.part = Some(P::new(&mut self.bench));
        }
    }

    pub fn with<T>(&mut self, call: impl FnOnce(&mut P, &mut Bench) -> T) -> T {
        let bench = &mut self.bench;
        let part = self.part.get_or_insert_with(|| P::new(bench));
        call(part, &mut self.bench)
    }

    pub fn wake(&mut self, at: Time) {
        self.bench.sleep();
        self.with(|part, bench| part.wake(bench, at));
    }

    pub fn burst(&mut self, at: Time, count: usize, rests: bool) {
        let pulses = &self.pulses[..count.min(PULSES)];
        if let Some(part) = &mut self.part {
            part.burst(&mut self.bench, at, pulses, rests);
        }
    }

    pub fn pass(&mut self, span: Span, volts: f64) {
        self.with(|part, bench| part.pass(bench, span, volts));
    }
}
