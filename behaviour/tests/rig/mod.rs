//! A part alone on a bench, each of its legs on a net of its own: a supply, and
//! pins that go where a test says and when, as those of a board do.

// Not every test that has it uses all of it.
#![allow(dead_code)]

use std::collections::BTreeMap;

use behaviour::{Coded, Dial, package, resistances};
use protobench_contracts::{
    Descriptor, Drive, Element, Engine, EngineError, Fidelity, Input, NodeId, Ohm, Output, PinId,
    PinInfo, Span, Stop, Time, Volt,
};
use protobench_core::{Bench, EngineId, NetId};
use protobench_parts::Load;

/// The legs that a supply is on, and not a pin.
const FED: [&str; 7] = ["GND", "VCC", "VEE", "VMOT", "VM", "12V", "5V"];
/// What a pin of a board is like to pull at, in ohms.
const PIN: f64 = 25.0;
/// How long a pin is left where it is before the next thing is done.
const REST: Span = Span::from_us(1);
/// How often a part is told that time went by.
const MS: Span = Span::from_ms(1);

/// The pins of a board, one for each leg of the part, that do what they were
/// told beforehand.
#[derive(Debug)]
struct Hand {
    descriptor: Descriptor,
    /// What is left to do, in order of when: which pin, and where it goes.
    todo: BTreeMap<(Time, u16), Option<f64>>,
    now: Time,
}

impl Engine for Hand {
    fn descriptor(&self) -> &Descriptor {
        &self.descriptor
    }

    fn now(&self) -> Time {
        self.now
    }

    fn next_event(&self) -> Option<Time> {
        self.todo.keys().next().map(|(at, _)| *at)
    }

    fn advance(&mut self, deadline: Time, out: &mut Vec<Output>) -> Result<Stop, EngineError> {
        let first = self.todo.first_entry();
        let Some(first) = first.filter(|first| first.key().0 <= deadline) else {
            self.now = deadline;
            return Ok(Stop::Deadline);
        };
        let ((at, pin), volts) = first.remove_entry();
        self.now = at;
        let drive = volts.map_or(Drive::HighZ, |volts| Drive::Source {
            voltage: Volt(volts),
            resistance: Ohm(PIN),
        });
        out.push(Output::Drive {
            pin: PinId(pin),
            drive,
        });
        Ok(Stop::Output)
    }

    fn apply(&mut self, at: Time, _: Input) -> Result<(), EngineError> {
        self.now = at;
        Ok(())
    }

    fn reset(&mut self) {
        self.todo.clear();
        self.now = Time::ZERO;
    }
}

pub struct Rig {
    pub bench: Bench,
    part: EngineId,
    hand: EngineId,
    names: &'static [&'static str],
    /// The net of each leg, one for all those called the same.
    nets: Vec<NetId>,
    at: Time,
    /// Until when the part was told that time went by.
    passed: Time,
}

impl Rig {
    /// The part `id` with these settings, so many volts on each of these legs,
    /// by the name it has, and so many ohms between these two. Legs that are
    /// called the same are all joined. Five milliseconds later.
    pub fn new(
        id: &str,
        settings: &[(&'static str, Dial)],
        volts: &[(&str, f64)],
        ohms: &[(&str, &str, f64)],
    ) -> Self {
        let mut bench = Bench::new();
        let part = bench.add(Coded::new(id, settings));
        let names = package(id).names.as_slice();
        let pins = names.iter().map(|name| PinInfo {
            name: (*name).into(),
        });
        let hand = bench.add(Hand {
            descriptor: Descriptor {
                name: "hand".into(),
                fidelity: Fidelity::Behaviour,
                capabilities: Vec::new(),
                pins: pins.collect(),
            },
            todo: BTreeMap::new(),
            now: Time::ZERO,
        });
        let place = |name: &str| names.iter().position(|other| *other == name).unwrap();
        let mut nets: Vec<NetId> = Vec::new();
        for (n, (pin, name)) in (0..).map(PinId).zip(names).enumerate() {
            let first = place(name);
            let net = if first == n {
                bench.net(*name)
            } else {
                nets[first]
            };
            nets.push(net);
            bench.connect(net, part, pin).unwrap();
            if first == n {
                bench.connect(net, hand, pin).unwrap();
            }
        }
        let is_fed = |leg: &str| FED.contains(&leg);
        for (leg, volts) in volts.iter().filter(|(leg, _)| is_fed(leg)) {
            let load = bench.add(Load::new(Volt(*volts), Ohm(0.01)));
            let net = nets[place(leg)];
            bench.connect(net, load, Load::PIN).unwrap();
        }
        let own = resistances(id, &[]).into_iter();
        let own = own.map(|([a, b], ohms)| (names[a], names[b], ohms));
        let all = own.chain(ohms.iter().copied());
        for (a, b, ohms) in all.filter(|(a, b, _)| a != b) {
            let resistor = Element::Resistor {
                a: NodeId(0),
                b: NodeId(0),
                resistance: Ohm(ohms),
            };
            bench
                .part(resistor, nets[place(a)], nets[place(b)])
                .unwrap();
        }
        let mut rig = Self {
            bench,
            part,
            hand,
            names,
            nets,
            at: Time::ZERO,
            passed: Time::ZERO,
        };
        for (leg, volts) in volts.iter().filter(|(leg, _)| !is_fed(leg)) {
            rig.sets(Time::ZERO, leg, Some(*volts));
        }
        rig.wait(Span::from_ms(5));
        rig
    }

    fn place(&self, leg: &str) -> usize {
        let place = self.names.iter().position(|name| *name == leg);
        place.unwrap_or_else(|| panic!("no leg is called {leg}"))
    }

    fn sets(&mut self, at: Time, leg: &str, volts: Option<f64>) {
        let pin = u16::try_from(self.place(leg)).unwrap();
        let hand = self.bench.engine_mut::<Hand>(self.hand).unwrap();
        hand.todo.insert((at, pin), volts);
    }

    /// Goes on for a while.
    pub fn wait(&mut self, span: Span) {
        self.at = self.at + span;
        self.bench.run_until(self.at).unwrap();
    }

    /// A pin goes to so many volts, or lets go, and what follows is over.
    pub fn puts(&mut self, leg: &str, volts: Option<f64>) {
        self.sets(self.at, leg, volts);
        self.wait(REST);
    }

    /// A pin goes high or low.
    pub fn set(&mut self, leg: &str, high: bool) {
        self.puts(leg, Some(if high { 5.0 } else { 0.0 }));
    }

    /// A pin goes up, and down again.
    pub fn pulse(&mut self, leg: &str) {
        self.set(leg, true);
        self.set(leg, false);
    }

    /// A pin goes up and down for the next 50 ms, this long each.
    pub fn beat(&mut self, leg: &str, half: Span) {
        let end = self.at + Span::from_ms(50);
        let (mut at, mut high) = (self.at, true);
        while at < end {
            self.sets(at, leg, Some(if high { 5.0 } else { 0.0 }));
            (at, high) = (at + half, !high);
        }
    }

    /// What one of its legs is at.
    pub fn volts(&self, leg: &str) -> f64 {
        let net = self.nets[self.place(leg)];
        self.bench.voltage(net).map_or(0.0, |volts| volts.0)
    }

    pub fn is_high(&self, leg: &str) -> bool {
        self.volts(leg) > 2.5
    }

    /// Which of these are high, a 1 for each, the last one first: as a number
    /// is written.
    pub fn bits(&self, legs: &[&str]) -> u32 {
        let all = legs.iter().rev();
        all.fold(0, |bits, leg| bits << 1 | u32::from(self.is_high(leg)))
    }

    /// What it is between two of them.
    pub fn across(&self, a: &str, b: &str) -> f64 {
        self.volts(a) - self.volts(b)
    }

    /// Whether it drives this leg, by its place.
    pub fn drives(&self, leg: u16) -> bool {
        let part: &Coded = self.bench.engine(self.part).unwrap();
        part.drives(PinId(leg)) != Drive::HighZ
    }

    /// What its first branch takes at so many volts, in amperes, over the last
    /// whole millisecond. A part is told of each as it ends, so what was before
    /// the first time this is asked counts as one.
    pub fn amperes(&mut self, volts: f64) -> f64 {
        let part: &mut Coded = self.bench.engine_mut(self.part).unwrap();
        let mut ohms = None;
        while self.passed + MS <= self.at {
            self.passed = self.passed + MS;
            ohms = part.resists(volts);
        }
        ohms.map_or(0.0, |ohms| volts / ohms)
    }
}
