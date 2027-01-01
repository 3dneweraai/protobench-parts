//! What feeds a circuit from a socket on the wall, and not from the board: so
//! many volts from its − to its +, up to 2 A.
//!
//! Its volts are from its own −, which is nowhere until something holds it. So
//! with that joined to nothing of the circuit it gives nothing here, as two
//! circuits with no ground in common hear nothing of each other.
//!
//! It comes up little by little, so that what fills the capacitors on it is no
//! blow. One that gives more than it can turns itself off, and tries again
//! after a while. So do the real ones.

use protobench_part::{Bench, Leg, Part, Span, Time, part};

/// Its positive side.
const PLUS: Leg = Leg(0);
/// Its other side, which its volts are from.
const MINUS: Leg = Leg(1);

/// The most it gives, in amperes.
const MOST: f64 = 2.0;
/// What it is like to pull at it, in ohms.
const INNER: f64 = 0.05;
/// Its − this far from the ground of the board is joined to something else.
const ASTRAY: f64 = 1.0;
/// For how long it gives more than it can: what fills a capacitor is over long
/// before.
const STANDS: Span = Span::from_ms(20);
const RESTS: Span = Span::from_ms(1_000);
/// It comes up by this many volts, this often: 12 V take 5 ms.
const CLIMB: f64 = 0.25;
const CLIMBS: Span = Span::from_us(100);
/// The voltages it hears leave: how far its + is below what it gives, which is
/// how much it gives, and its −.
const GIVES: usize = 0;
const ASIDE: usize = 1;

/// The supply.
#[derive(Debug)]
pub struct Supply {
    volts: f64,
    /// How many of them it gives by now, as it comes up.
    given: f64,
    /// When it gives some more.
    climbs: Option<Time>,
    /// Whether something holds its −.
    is_held: bool,
    /// Since when it gives more than it can.
    over: Option<Time>,
    /// Until when it is off.
    off: Option<Time>,
}

impl Supply {
    /// It is told of its sides again once they are something else to it.
    fn minds(&self, bench: &mut Bench) {
        const ALL: f64 = f64::INFINITY;
        let most = MOST * INNER;
        if self.over.is_some() {
            bench.leaves(GIVES, most.next_up(), ALL);
        } else {
            bench.leaves(GIVES, -ALL, most);
        }
        // While it gives nothing its − is nothing to it.
        let aside = if self.is_held && self.off.is_none() {
            ASTRAY
        } else {
            ALL
        };
        bench.leaves(ASIDE, -aside, aside);
    }

    fn rest(&mut self, at: Time) {
        (self.over, self.off) = (None, Some(at + RESTS));
        (self.given, self.climbs) = (0.0, None);
    }

    /// How many volts above its − its + is to be, if it holds it.
    fn gives(&mut self, bench: &Bench, at: Time) -> Option<f64> {
        if !self.is_held || self.off.is_some() {
            (self.given, self.climbs) = (0.0, None);
            return None;
        }
        if bench.volts(MINUS).abs() > ASTRAY {
            self.rest(at);
            return None;
        }
        if self.given < self.volts && self.climbs.is_none_or(|when| when <= at) {
            self.given = (self.given + CLIMB).min(self.volts);
            self.climbs = (self.given < self.volts).then(|| at + CLIMBS);
        }
        Some(self.given)
    }

    /// Does what it is time for, and asks to be called for the next.
    fn goes_on(&mut self, bench: &mut Bench, at: Time) {
        if self.off.is_some_and(|until| until <= at) {
            self.off = None;
        }
        if self.over.is_some_and(|since| since + STANDS <= at) {
            self.rest(at);
        }
        if let Some(given) = self.gives(bench, at) {
            bench.pull_above(PLUS, MINUS, given, INNER);
        } else {
            bench.let_go(PLUS);
        }
        self.minds(bench);
        let stands = self.over.map(|since| since + STANDS);
        let next = [stands, self.off, self.climbs];
        if let Some(next) = next.into_iter().flatten().min() {
            bench.wake_at(next);
        }
    }
}

impl Part for Supply {
    fn new(bench: &mut Bench) -> Self {
        Self {
            volts: bench.setting(0),
            given: 0.0,
            climbs: None,
            is_held: false,
            over: None,
            off: None,
        }
    }

    fn held(&mut self, bench: &mut Bench, at: Time, _: Leg, is_held: bool) {
        // It looks at it at once, with all that changed with it.
        self.is_held = is_held;
        bench.wake_at(at);
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        let is_over = bench.stands_at(GIVES) > MOST * INNER;
        self.over = is_over.then(|| self.over.unwrap_or(at));
        self.goes_on(bench, at);
    }
}

part!(Supply);
