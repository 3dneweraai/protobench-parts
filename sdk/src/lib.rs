//! What the code of a part of [Protobench](https://protobench.3dneweraai.com)
//! is written with.
//!
//! A part whose legs do no more than a resistor, a diode or a contact does
//! needs no code: its `part.json` says it all. Code is for what has a memory or
//! a clock. It is one type that is a [`Part`], and one line, [`part!`]:
//!
//! ```
//! use protobench_part::{Bench, Leg, Part, Time, part};
//!
//! /// A lamp that is on from one touch of its leg to the next.
//! #[derive(Default)]
//! struct Lamp {
//!     is_on: bool,
//! }
//!
//! const GND: Leg = Leg(0);
//! const VCC: Leg = Leg(1);
//! const TOUCH: Leg = Leg(2);
//! const OUT: Leg = Leg(3);
//!
//! impl Part for Lamp {
//!     fn new(_: &mut Bench) -> Self {
//!         Self::default()
//!     }
//!
//!     fn heard(&mut self, bench: &mut Bench, _: Time) {
//!         if bench.is_high(TOUCH) {
//!             self.is_on = !self.is_on;
//!             bench.pull(OUT, if self.is_on { VCC } else { GND }, 100.0);
//!         }
//!     }
//! }
//!
//! part!(Lamp);
//! # fn main() {}
//! ```
//!
//! It is called for what the `code` of its `part.json` says it hears, and for
//! nothing else. It has no clock, no chance, no file and no network: the same
//! calls give the same run, on every computer.

mod bench;
mod shows;
mod time;

pub use bench::{Bench, CLOSED, Leg, OPEN};
pub use shows::{Asked, Characters, Dots, Hours, Knob, Lights, Looks, Picture, Shows, Steps, Tone};
pub use time::{Span, Time};

#[doc(hidden)]
pub use bench::{Block, Running};

/// The code of a part. All but [`Part::new`] is there to be left out.
pub trait Part {
    /// Power is about to come to the bench: the part as it is out of its box.
    fn new(bench: &mut Bench) -> Self;

    /// A hand set it to something else: see [`Bench::setting`].
    fn set(&mut self, bench: &mut Bench) {
        let _ = bench;
    }

    /// Its own supply came or went, by the `fed` of its `part.json`. Without
    /// it the bench lets go of its legs, and calls it for nothing else but
    /// [`Part::pass`] and the [`Part::wake`] it asked for. What it keeps is
    /// kept: what forgets with no power forgets here. The levels of its legs
    /// are known already.
    fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        let _ = (bench, at, is_fed);
    }

    /// A leg it hears the `level` of went high or low: see
    /// [`Bench::is_high`].
    fn heard(&mut self, bench: &mut Bench, at: Time) {
        let _ = (bench, at);
    }

    /// The voltage between two legs it hears the `step` of moved, to this.
    fn stepped(&mut self, bench: &mut Bench, at: Time, volts: f64) {
        let _ = (bench, at, volts);
    }

    /// Something holds a leg it hears that of, or nothing does any more: a leg
    /// that nothing holds is at no voltage at all, and not at 0 V.
    fn held(&mut self, bench: &mut Bench, at: Time, leg: Leg, is_held: bool) {
        let _ = (bench, at, leg, is_held);
    }

    /// The voltage of a leg it hears the `volts` of changed.
    fn moved(&mut self, bench: &mut Bench, at: Time, leg: Leg) {
        let _ = (bench, at, leg);
    }

    /// Pulses came on a leg it hears the `pulses` of: for how many picoseconds
    /// it was high in each. `rests` once the wire does; before that, only that
    /// no more fit in one call.
    fn burst(&mut self, bench: &mut Bench, at: Time, pulses: &[u64], rests: bool) {
        let _ = (bench, at, pulses, rests);
    }

    /// Somebody called its address on the I²C bus, to read from it or to
    /// write.
    fn called(&mut self, bench: &mut Bench, at: Time, reads: bool) {
        let _ = (bench, at, reads);
    }

    /// A byte came on the I²C bus. `false` refuses it.
    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        let _ = (bench, at, byte);
        true
    }

    /// The next byte for who reads from it on the I²C bus.
    fn give(&mut self, bench: &mut Bench, at: Time) -> u8 {
        let _ = (bench, at);
        0xff
    }

    /// Who called it on the I²C bus is done with it.
    fn released(&mut self, bench: &mut Bench, at: Time) {
        let _ = (bench, at);
    }

    /// Its select went low on the SPI bus: a talk with it begins, and this is
    /// the word it sends while the first one comes in.
    fn selected(&mut self, bench: &mut Bench, at: Time) -> u16 {
        let _ = (bench, at);
        0xffff
    }

    /// A word came on the SPI bus. This is the one it sends while the next
    /// comes in.
    fn swap(&mut self, bench: &mut Bench, at: Time, word: u16) -> u16 {
        let _ = (bench, at, word);
        0xffff
    }

    /// Its select went high. A word that was cut short is not told.
    fn deselected(&mut self, bench: &mut Bench, at: Time) {
        let _ = (bench, at);
    }

    /// A hand holds down one of its `keys`, or lets go of it, told by its place
    /// among them. What is held down is let go sooner or later, however short it
    /// was.
    fn pressed(&mut self, bench: &mut Bench, at: Time, key: usize, is_down: bool) {
        let _ = (bench, at, key, is_down);
    }

    /// The time it asked for came: see [`Bench::wake_at`]. Or a voltage it hears
    /// leave did before that: see [`Bench::leaves`]. What it asked for is over
    /// then too, and it asks again.
    fn wake(&mut self, bench: &mut Bench, at: Time) {
        let _ = (bench, at);
    }

    /// Time went by, a millisecond or less, with this voltage across the first
    /// of its branches. This is for one that `passes`, and where what its
    /// branches resist is told: see [`Bench::resists`].
    fn pass(&mut self, bench: &mut Bench, span: Span, volts: f64) {
        let _ = (bench, span, volts);
    }
}

/// Makes a module of a [`Part`].
#[macro_export]
macro_rules! part {
    ($part:ty) => {
        #[cfg(target_arch = "wasm32")]
        #[allow(missing_docs, unsafe_code, static_mut_refs)]
        mod protobench_module {
            // The name of the part is one of where this is written.
            #[allow(unused_imports)]
            use super::*;
            use $crate::{Leg, Part, Running, Span, Time};

            // One thread, and no call of the bench inside another: this is
            // only ever held once.
            static mut RUNNING: Running<$part> = Running::new();

            fn running() -> &'static mut Running<$part> {
                unsafe { &mut RUNNING }
            }

            #[unsafe(no_mangle)]
            pub extern "C" fn protobench_1() -> i32 {
                running().block()
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn set() {
                running().set();
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn fed(at: Time, is_fed: i32) {
                running().with(|part, bench| <$part as Part>::fed(part, bench, at, is_fed != 0));
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn heard(at: Time, _: i64) {
                running().with(|part, bench| <$part as Part>::heard(part, bench, at));
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn stepped(at: Time, volts: f64) {
                running().with(|part, bench| <$part as Part>::stepped(part, bench, at, volts));
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn held(at: Time, leg: i32, is_held: i32) {
                running().with(|part, bench| {
                    <$part as Part>::held(part, bench, at, Leg(leg as usize), is_held != 0)
                });
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn moved(at: Time, leg: i32) {
                running()
                    .with(|part, bench| <$part as Part>::moved(part, bench, at, Leg(leg as usize)));
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn burst(at: Time, count: i32, rests: i32) {
                running().burst(at, count as usize, rests != 0);
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn called(at: Time, reads: i32) {
                running().with(|part, bench| <$part as Part>::called(part, bench, at, reads != 0));
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn take(at: Time, byte: i32) -> i32 {
                let take = |part: &mut $part, bench: &mut _| {
                    <$part as Part>::take(part, bench, at, byte as u8)
                };
                i32::from(running().with(take))
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn give(at: Time) -> i32 {
                i32::from(running().with(|part, bench| <$part as Part>::give(part, bench, at)))
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn released(at: Time) {
                running().with(|part, bench| <$part as Part>::released(part, bench, at));
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn selected(at: Time) -> i32 {
                i32::from(running().with(|part, bench| <$part as Part>::selected(part, bench, at)))
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn swap(at: Time, word: i32) -> i32 {
                let swap = |part: &mut $part, bench: &mut _| {
                    <$part as Part>::swap(part, bench, at, word as u16)
                };
                i32::from(running().with(swap))
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn deselected(at: Time) {
                running().with(|part, bench| <$part as Part>::deselected(part, bench, at));
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn pressed(at: Time, key: i32, is_down: i32) {
                running().with(|part, bench| {
                    <$part as Part>::pressed(part, bench, at, key as usize, is_down != 0)
                });
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn wake(at: Time) {
                running().wake(at);
            }
            #[unsafe(no_mangle)]
            pub extern "C" fn pass(span: Span, volts: f64) {
                running().pass(span, volts);
            }
        }
    };
}
