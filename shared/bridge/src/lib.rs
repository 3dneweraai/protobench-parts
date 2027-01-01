//! The outputs of a driver of motors: each goes to the supply of the motors, to
//! ground or to neither, and keeps some volts for itself on the way.
//!
//! One made of plain transistors keeps a volt or so however little goes through
//! it, and more as more does. One made of field-effect ones is a small
//! resistance, and nothing else.

use protobench_part::{Bench, Leg, Span, Time};
use rotor::Taken;

/// What goes into an output that is low without it keeping its volt, in
/// amperes: less than any motor or light takes.
const NOTHING: f64 = 1e-3;

/// What an output keeps for itself on one side: so many volts, and so many more
/// for each ampere.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keeps {
    /// However little goes through it.
    pub volts: f64,
    /// As more does.
    pub ohms: f64,
}

/// How its outputs are made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Make {
    /// What feeds the motors, and the ground of them all.
    pub supply: Leg,
    /// Where what comes back goes.
    pub ground: Leg,
    /// The side of the supply.
    pub high: Keeps,
    /// The side of the ground.
    pub low: Keeps,
}

/// Where an output is taken.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum To {
    /// Nowhere: what is on it is left alone.
    #[default]
    Off,
    /// To ground.
    Low,
    /// To the supply of the motors.
    High,
}

#[derive(Debug, Clone, Copy)]
struct Output {
    leg: Leg,
    to: To,
    /// Whether enough goes into it, while it is low, for it to keep its volt.
    takes: bool,
    /// Whether what is on it is less than that volt: then it is left at ground
    /// until it is told something else.
    is_weak: bool,
}

/// So many outputs on one supply. The part hears the `pull` of each leave, in
/// their order and before anything else, where its low side keeps volts.
#[derive(Debug)]
pub struct Bridge<const N: usize> {
    make: Make,
    outputs: [Output; N],
    /// What they gave since it was last told, in ampere seconds, until when it
    /// was counted, and when it was told.
    gave: f64,
    counted: Time,
    told: Time,
    taken: Taken,
}

impl<const N: usize> Bridge<N> {
    /// All of them off.
    #[must_use]
    pub fn new(make: Make, legs: [Leg; N]) -> Self {
        let outputs = legs.map(|leg| Output {
            leg,
            to: To::Off,
            takes: true,
            is_weak: false,
        });
        Self {
            make,
            outputs,
            gave: 0.0,
            counted: Time::ZERO,
            told: Time::ZERO,
            taken: Taken::default(),
        }
    }

    /// Takes each where it says, from `at` on.
    pub fn go(&mut self, bench: &mut Bench, at: Time, to: [To; N]) {
        // Until now they were where they were.
        self.count(bench, at);
        for (n, to) in to.into_iter().enumerate() {
            if self.outputs[n].to != to {
                self.outputs[n].to = to;
                self.outputs[n].is_weak = false;
                self.drive(bench, n);
            }
        }
    }

    fn drive(&self, bench: &mut Bench, n: usize) {
        let Make {
            supply,
            ground,
            high,
            low,
        } = self.make;
        let output = &self.outputs[n];
        let keeps = output.takes && !output.is_weak;
        match output.to {
            To::Off => bench.let_go(output.leg),
            To::High => bench.pull_above(output.leg, supply, -high.volts, high.ohms),
            To::Low if keeps => bench.pull_above(output.leg, ground, low.volts, low.ohms),
            To::Low => bench.pull(output.leg, ground, low.ohms),
        }
        if low.volts == 0.0 {
            return;
        }
        // What goes into it lifts it above what it is pulled to.
        const ALL: f64 = f64::INFINITY;
        let (from, to) = match output.to {
            To::Low if keeps => (-ALL, 0.0),
            To::Low if !output.is_weak => (-NOTHING * low.ohms, ALL),
            _ => (-ALL, ALL),
        };
        bench.leaves(n, from, to);
    }

    /// Something else goes into one of those that are low.
    pub fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.count(bench, at);
        let low = self.make.low;
        for n in 0..N {
            let output = self.outputs[n];
            if output.to != To::Low || output.is_weak {
                continue;
            }
            let below = bench.stands_at(n);
            if output.takes && below > 0.0 {
                // It is no source: with less on it than it keeps, it keeps
                // nothing.
                self.outputs[n].is_weak = true;
            } else if !output.takes && below < -NOTHING * low.ohms {
                self.outputs[n].takes = true;
            } else {
                continue;
            }
            self.drive(bench, n);
        }
    }

    /// What its outputs give, in amperes, all of it out of its supply.
    fn amperes(&self, bench: &Bench) -> f64 {
        let Make { supply, high, .. } = self.make;
        let gives = self.outputs.iter().filter(|output| output.to == To::High);
        let gives = gives.map(|output| {
            let kept = bench.volts(supply) - high.volts - bench.volts(output.leg);
            (kept / high.ohms).max(0.0)
        });
        gives.sum()
    }

    fn count(&mut self, bench: &Bench, at: Time) {
        self.gave += self.amperes(bench) * (at - self.counted).as_secs_f64();
        self.counted = at.max(self.counted);
    }

    /// Says what the first branch of the part resists, which was at so many
    /// volts for a while, with so many amperes more than what the outputs gave
    /// on average: one that goes on and off a thousand times a second is seen as
    /// the supply sees it.
    pub fn pass(&mut self, bench: &mut Bench, span: Span, volts: f64, more: f64) {
        self.told = self.told + span;
        self.count(bench, self.told);
        let gave = std::mem::take(&mut self.gave) / span.as_secs_f64().max(1e-9);
        self.taken.tell(bench, gave + more, volts);
    }
}
