//! A supply of its own, by what is put on its two sides.

use behaviour::{Adapter, Coded};
use protobench_contracts::{Drive, Element, Farad, NodeId, Ohm, PinId, Span, Time, Volt};
use protobench_core::{Bench, EngineId, NetId, PartId};
use protobench_parts::Load;

struct Table {
    bench: Bench,
    supply: EngineId,
    plus: NetId,
    minus: NetId,
    load: PartId,
}

impl Table {
    /// One of 12 V with something of so many ohms across it, and its − at so
    /// many volts, where it is anywhere.
    fn new(ohms: f64, minus_at: Option<f64>) -> Self {
        let load = Element::Resistor {
            a: NodeId(0),
            b: NodeId(0),
            resistance: Ohm(ohms),
        };
        Self::across(load, minus_at.map(|volts| (volts, 0.001)))
    }

    /// The same with anything across it, and its − by so many ohms to there.
    fn across(load: Element, ground: Option<(f64, f64)>) -> Self {
        let mut bench = Bench::new();
        // The ground is there before anything is plugged in.
        let ground = ground.map(|(volts, ohms)| bench.add(Load::new(Volt(volts), Ohm(ohms))));
        let supply = bench.add(Adapter::new(12.0));
        let [plus, minus] =
            [(Adapter::PLUS, "+"), (Adapter::MINUS, "-")].map(|(pin, name): (PinId, &str)| {
                let net = bench.net(name);
                bench.connect(net, supply, pin).unwrap();
                net
            });
        if let Some(ground) = ground {
            bench.connect(minus, ground, Load::PIN).unwrap();
        }
        let load = bench.part(load, plus, minus).unwrap();
        Self {
            bench,
            supply,
            plus,
            minus,
            load,
        }
    }

    fn volts(&mut self, ms: u64) -> Option<f64> {
        let until = Time::ZERO + Span::from_ms(ms);
        self.bench.run_until(until).unwrap();
        self.bench.voltage(self.plus).map(|volts| volts.0)
    }

    /// What it does with its +.
    fn drive(&self) -> Drive {
        let supply = self.bench.engine::<Coded>(self.supply).unwrap();
        supply.drives(Adapter::PLUS)
    }

    /// What it gives, in amperes.
    fn amperes(&self) -> f64 {
        match self.drive() {
            Drive::HighZ => 0.0,
            Drive::Source {
                voltage,
                resistance,
            } => (voltage.0 - self.bench.voltage(self.plus).unwrap().0) / resistance.0,
        }
    }

    /// With its − held, it lets go of its + for no other reason.
    fn is_off(&self) -> bool {
        self.drive() == Drive::HighZ
    }
}

#[test]
fn it_holds_its_volts_over_its_own_ground_with_what_it_feeds_on_it() {
    let mut table = Table::new(12.0, Some(0.0));
    let volts = table.volts(10).unwrap();
    assert!((11.9..12.0).contains(&volts), "{volts}");
    assert!((table.amperes() - 1.0).abs() < 0.01);
    // The ground may be a little off, by the wires to it.
    let volts = Table::new(12.0, Some(0.3)).volts(10).unwrap();
    assert!((12.2..12.3).contains(&volts), "{volts}");
}

#[test]
fn it_gives_nothing_while_its_minus_is_on_no_ground() {
    let mut table = Table::new(12.0, None);
    assert_eq!(table.volts(10), None);
    assert_eq!(table.bench.voltage(table.minus), None);
    // Nor on something that is no ground.
    let mut table = Table::new(12.0, Some(5.0));
    assert!((table.volts(10).unwrap() - 5.0).abs() < 0.01);
    assert!(table.is_off());
}

#[test]
fn it_turns_itself_off_when_it_gives_too_much_and_tries_again() {
    // 1.9 A it gives for ever.
    let mut table = Table::new(6.3, Some(0.0));
    assert!(table.volts(3_000).unwrap() > 11.8);

    let mut table = Table::new(2.0, Some(0.0));
    assert!(table.volts(19).unwrap() > 11.0);
    assert!(table.volts(25).unwrap() < 0.01);
    assert!(table.is_off());
    assert!(table.volts(1_000).unwrap() < 0.01);
    assert!(table.volts(1_035).unwrap() > 11.0);
    assert!(table.volts(1_050).unwrap() < 0.01);
    // With the short gone it is as it was.
    table.bench.set_resistance(table.load, Ohm(100.0)).unwrap();
    assert!(table.volts(2_100).unwrap() > 11.9);
    assert!(!table.is_off());
}

#[test]
fn it_is_put_back_as_it_was_while_it_rests() {
    let mut table = Table::new(2.0, Some(0.0));
    table.volts(500);
    let mut kept = Vec::new();
    table.bench.snapshot(&mut kept).unwrap();
    assert!(table.volts(1_035).unwrap() > 11.0);
    table.bench.rewind(&mut &kept[..]).unwrap();
    assert!(table.is_off());
    assert!(table.volts(1_000).unwrap() < 0.01);
    assert!(table.volts(1_035).unwrap() > 11.0);
}

/// At once, 12 V on an empty capacitor are hundreds of amperes, and the wires
/// to the ground lift by it: no supply does that, for it comes up in a while.
#[test]
fn a_capacitor_across_it_does_not_turn_it_off() {
    for farads in [1e-7, 1e-4, 1e-3] {
        let capacitor = Element::Capacitor {
            a: NodeId(0),
            b: NodeId(0),
            capacitance: Farad(farads),
        };
        let mut table = Table::across(capacitor, Some((0.0, 0.1)));
        assert!(table.volts(2).unwrap() < 6.0);
        assert!(!table.is_off(), "{farads}");
        let volts = table.volts(20).unwrap();
        assert!((volts - 12.0).abs() < 0.02, "{farads}: {volts}");
        assert!(!table.is_off(), "{farads}");
    }
}
