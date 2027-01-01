//! A part alone on a bench, each of its legs on a net of its own: voltages held
//! on some of them, and resistors between others.

// Not every test that has it uses all of it.
#![allow(dead_code)]

use behaviour::{Coded, Dial, package, resistances};
use protobench_contracts::{Element, NodeId, Ohm, PinId, Span, Time, Volt};
use protobench_core::{Bench, EngineId, NetId};
use protobench_parts::Load;

/// What a pin of a board is like to pull at, in ohms.
const PIN: f64 = 25.0;

pub struct Rig {
    pub bench: Bench,
    pub part: EngineId,
    nets: Vec<NetId>,
}

impl Rig {
    /// The part `id` with these settings, so many volts on each of these legs,
    /// by the name it has, and so many ohms between these two. Legs that are
    /// called the same are all joined.
    pub fn new(
        id: &str,
        settings: &[(&str, Dial)],
        volts: &[(&str, f64)],
        ohms: &[(&str, &str, f64)],
    ) -> Self {
        let mut bench = Bench::new();
        let part = bench.add(Coded::new(id, settings));
        let names = &package(id).names;
        let nets: Vec<_> = names.iter().map(|name| bench.net(*name)).collect();
        for (pin, net) in (0..).map(PinId).zip(&nets) {
            bench.connect(*net, part, pin).unwrap();
        }
        for (leg, volts) in volts {
            let inner = if matches!(*leg, "GND" | "VCC" | "VMOT" | "VM" | "12V") {
                0.01
            } else {
                PIN
            };
            let load = bench.add(Load::new(Volt(*volts), Ohm(inner)));
            let net = bench.net(*leg);
            bench.connect(net, load, Load::PIN).unwrap();
        }
        let own = resistances(id, &[]).into_iter();
        let own = own.map(|([a, b], ohms)| (names[a], names[b], ohms));
        for (a, b, ohms) in own.chain(ohms.iter().copied()).filter(|(a, b, _)| a != b) {
            let resistor = Element::Resistor {
                a: NodeId(0),
                b: NodeId(0),
                resistance: Ohm(ohms),
            };
            let (a, b) = (bench.net(a), bench.net(b));
            bench.part(resistor, a, b).unwrap();
        }
        let mut rig = Self { bench, part, nets };
        rig.until(Span::from_ms(5));
        rig
    }

    pub fn until(&mut self, after: Span) {
        self.bench.run_until(Time::ZERO + after).unwrap();
    }

    /// What one of its legs is at.
    pub fn volts(&mut self, leg: &str) -> f64 {
        let net = self.bench.net(leg);
        self.bench.voltage(net).map_or(0.0, |volts| volts.0)
    }

    /// What it is between two of them.
    pub fn across(&mut self, a: &str, b: &str) -> f64 {
        self.volts(a) - self.volts(b)
    }

    /// Whether it drives this leg.
    pub fn drives(&self, leg: usize) -> bool {
        let part: &Coded = self.bench.engine(self.part).unwrap();
        let pin = PinId(u16::try_from(leg).unwrap());
        part.drives(pin) != protobench_contracts::Drive::HighZ
    }

    /// What its first branch takes at so many volts, in amperes.
    pub fn amperes(&mut self, volts: f64) -> f64 {
        let part: &mut Coded = self.bench.engine_mut(self.part).unwrap();
        part.resists(volts).map_or(0.0, |ohms| volts / ohms)
    }
}
