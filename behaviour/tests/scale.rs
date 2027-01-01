//! A load cell on its amplifier, and a master that takes the number out of it
//! bit by bit.

mod wires;

use behaviour::{Coded, resistances};
use protobench_contracts::{Element, NodeId, Ohm, PinId, Span, Time, Volt};
use protobench_core::{Bench, NetId};
use protobench_parts::Load;
use wires::{Master, Script};

/// Counts to a gram on the cell of 5 kg, and what it says with nothing on it:
/// 1 mV for each volt, of the half a volt for each at a gain of 128.
const GRAM: f64 = 0.001 / 5_000.0 * 256.0 * 8_388_608.0;
const EMPTY: f64 = 200.0 * GRAM;

struct Desk {
    bench: Bench,
    data: NetId,
    feed: NetId,
}

impl Desk {
    /// A cell with so many grams on it, which the master reads by `script`,
    /// with `SCK` held low from the start and the wires of `B` on the cell
    /// too.
    fn new(grams: f64, script: &Script) -> Self {
        let mut bench = Bench::new();
        let scale = bench.add(Coded::new("hx711", &[]));
        let names = ["GND", "DT", "SCK", "5V", "E+", "E-", "A-", "A+"];
        let [ground, data, clock, supply, feed, back, minus, plus] =
            names.map(|name| bench.net(name));
        let nets = [
            ground, data, clock, supply, feed, back, minus, plus, minus, plus,
        ];
        for (pin, net) in (0..).map(PinId).zip(nets) {
            bench.connect(net, scale, pin).unwrap();
        }
        let joins = [(back, ground, 1e-3)];
        let cell = [feed, back, minus, plus];
        let cell = resistances("load_cell", &[("grams", grams)])
            .into_iter()
            .map(|([from, to], ohms)| (cell[from], cell[to], ohms));
        for (from, to, ohms) in cell.chain(joins) {
            let resistor = Element::Resistor {
                a: NodeId(0),
                b: NodeId(0),
                resistance: Ohm(ohms),
            };
            bench.part(resistor, from, to).unwrap();
        }
        let master = bench.add(Master::new(script));
        bench.connect(clock, master, Master::SCL).unwrap();
        for (net, volts, ohms) in [
            (ground, 0.0, 0.05),
            (supply, 5.0, 0.05),
            (clock, 5.0, 100.0),
        ] {
            let load = bench.add(Load::new(Volt(volts), Ohm(ohms)));
            bench.connect(net, load, Load::PIN).unwrap();
        }
        Self { bench, data, feed }
    }

    fn at(&mut self, at: Time, net: NetId) -> f64 {
        self.bench.run_until(at).unwrap();
        self.bench.voltage(net).map_or(0.0, |volts| volts.0)
    }

    /// The numbers read, one for each 24 of what the master looked at.
    fn reads(&mut self, script: &Script) -> Vec<i32> {
        let data = self.data;
        let looks = script.looks.iter().map(|at| self.at(*at, data) > 2.5);
        let bits: Vec<_> = looks.collect();
        let all = bits.chunks(24).map(|bits| {
            let number = bits.iter().fold(0, |sum, one| sum << 1 | u32::from(*one));
            (number << 8).cast_signed() >> 8
        });
        all.collect()
    }
}

/// `SCK` is pulled down by the master and lets go to go up.
fn script(from_ms: u64) -> Script {
    let mut script = Script::default();
    script.moves.push((Time::ZERO, 1, true));
    script.wait(Span::from_ms(from_ms));
    script
}

/// A reading of 24 bits, and so many pulses more.
fn read(script: &mut Script, more: usize) {
    for n in 0..24 + more {
        script.moves.push((script.at, 1, false));
        if n < 24 {
            script.looks.push(script.at + Span::from_us(1));
        }
        script.moves.push((script.at + Span::from_us(2), 1, true));
        script.wait(Span::from_us(4));
    }
}

#[test]
fn it_says_what_is_on_the_cell_to_a_hundredth_of_a_gram() {
    for grams in [0.0, 1.0, 1_000.0, 5_000.0] {
        let mut script = script(450);
        read(&mut script, 1);
        let said = Desk::new(grams, &script).reads(&script);
        let want = EMPTY + grams * GRAM;
        assert!((f64::from(said[0]) - want).abs() < 5.0, "{said:?} {want}");
    }
}

#[test]
fn a_new_number_comes_every_tenth_of_a_second_after_the_first() {
    let mut script = script(450);
    read(&mut script, 1);
    let after = script.at;
    let mut desk = Desk::new(100.0, &script);
    let (ms, data) = (Span::from_ms(1), desk.data);
    let first = Time::ZERO + Span::from_ms(400);
    assert!(desk.at(Time::ZERO + Span::from_ms(399), data) > 4.5);
    assert!(desk.at(first + ms, data) < 0.5);
    // Read, it waits for the next.
    assert!(desk.at(after + ms, data) > 4.5);
    assert!(desk.at(first + Span::from_ms(99), data) > 4.5);
    assert!(desk.at(first + Span::from_ms(102), data) < 0.5);
}

#[test]
fn the_pulses_after_the_last_bit_say_what_it_measures_next() {
    let mut script = script(450);
    read(&mut script, 2);
    script.wait(Span::from_ms(450));
    read(&mut script, 3);
    script.wait(Span::from_ms(450));
    read(&mut script, 1);
    let said = Desk::new(1_000.0, &script).reads(&script);
    let [a128, b32, a64] = said[..] else {
        panic!("{said:?}");
    };
    assert!((b32 * 4 - a128).abs() < 8, "{said:?}");
    assert!((a64 * 2 - a128).abs() < 8, "{said:?}");
}

#[test]
fn with_its_clock_left_high_it_sleeps_and_the_cell_with_it() {
    let mut script = script(450);
    script.moves.push((script.at, 1, false));
    let asleep = script.at;
    script.wait(Span::from_ms(100));
    script.moves.push((script.at, 1, true));
    let awake = script.at;
    let mut desk = Desk::new(0.0, &script);
    let (us, feed, data) = (Span::from_us, desk.feed, desk.data);
    assert!((desk.at(asleep + us(50), feed) - 4.3).abs() < 0.01);
    assert!(desk.at(asleep + us(70), feed) < 0.01);
    assert!(desk.at(awake + us(10), feed) > 4.2);
    assert!(desk.at(awake + Span::from_ms(399), data) > 4.5);
    assert!(desk.at(awake + Span::from_ms(401), data) < 0.5);
}
