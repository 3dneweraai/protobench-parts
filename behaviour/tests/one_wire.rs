//! Thermometers that share one wire, with the resistor that pulls it up and a
//! master that asks them, bit by bit.

mod wires;

use behaviour::{Dial, Thermometer};
use protobench_contracts::{Element, NodeId, Ohm, Span, Time, Volt};
use protobench_core::{Bench, NetId, PartId};
use protobench_parts::{Asked, Load};
use wires::{Master, Script};

/// What the master does to the wire, and when it looks at it.
#[derive(Default)]
struct Talk(Script);

impl Talk {
    fn low(&mut self, us: u64) {
        self.0.moves.push((self.0.at, 0, true));
        self.0.wait(Span::from_us(us));
        self.0.moves.push((self.0.at, 0, false));
    }

    /// Holds the wire for a reset, and looks whether somebody is there.
    fn reset(&mut self) {
        self.low(480);
        self.0.looks.push(self.0.at + Span::from_us(70));
        self.0.wait(Span::from_us(480));
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            for bit in 0..8 {
                self.bit(byte >> bit & 1 == 1);
            }
        }
    }

    fn bit(&mut self, one: bool) {
        let held = if one { 6 } else { 60 };
        self.low(held);
        self.0.wait(Span::from_us(70 - held));
    }

    fn read(&mut self, bits: usize) {
        for _ in 0..bits {
            self.0.looks.push(self.0.at + Span::from_us(13));
            self.low(3);
            self.0.wait(Span::from_us(67));
        }
    }
}

/// Some thermometers on a wire.
struct Desk {
    bench: Bench,
    wire: NetId,
    /// What joins the supply to ground when it is closed.
    short: PartId,
    asked: Vec<Asked>,
}

impl Desk {
    fn new(talk: &Talk, pull_up: Option<f64>, all: &[(u8, &Dial)]) -> Self {
        let mut bench = Bench::new();
        let [ground, supply, wire] = ["GND", "5V", "DQ"].map(|name| bench.net(name));
        let mut asked = Vec::new();
        for (which, warm) in all {
            let sensor = Thermometer::new((*warm).clone(), *which);
            asked.push(sensor.works().asked().unwrap().clone());
            let sensor = bench.add(sensor);
            for (net, pin) in [
                (ground, Thermometer::GND),
                (supply, Thermometer::VDD),
                (wire, Thermometer::DQ),
            ] {
                bench.connect(net, sensor, pin).unwrap();
            }
        }
        let master = bench.add(Master::new(&talk.0));
        bench.connect(wire, master, Master::SDA).unwrap();
        let mut loads = vec![(ground, 0.0, 0.05), (supply, 5.0, 0.05)];
        loads.extend(pull_up.map(|ohms| (wire, 5.0, ohms)));
        for (net, volts, ohms) in loads {
            let load = bench.add(Load::new(Volt(volts), Ohm(ohms)));
            bench.connect(net, load, Load::PIN).unwrap();
        }
        let short = Element::Resistor {
            a: NodeId(0),
            b: NodeId(0),
            resistance: Ohm(1e-4),
        };
        let short = bench.part(short, supply, ground).unwrap();
        bench.set_open(short, true).unwrap();
        Self {
            bench,
            wire,
            short,
            asked,
        }
    }

    /// Whether the wire was high each time the master looked.
    fn looks(&mut self, talk: &Talk) -> Vec<bool> {
        let volts = |at: &Time| {
            self.bench.run_until(*at).unwrap();
            self.bench.voltage(self.wire).map_or(0.0, |volts| volts.0)
        };
        talk.0.looks.iter().map(volts).map(|v| v > 2.5).collect()
    }
}

fn bytes(bits: &[bool]) -> Vec<u8> {
    let byte = |bits: &[bool; 8]| bits.iter().rfold(0, |byte, bit| byte << 1 | u8::from(*bit));
    bits.as_chunks().0.iter().map(byte).collect()
}

/// A talk that waits until what was fed has settled.
fn talk() -> Talk {
    let mut talk = Talk::default();
    talk.0.wait(Span::from_ms(2));
    talk
}

const SKIP: u8 = 0xcc;
const CONVERT: u8 = 0x44;
const READ: u8 = 0xbe;

#[test]
fn it_says_85_until_it_measured_and_then_how_warm_it_is() {
    let mut talk = talk();
    for wait in [700, 51, 10] {
        talk.reset();
        talk.write(&[SKIP, READ]);
        talk.read(72);
        if wait == 700 {
            talk.reset();
            talk.0.looks.pop();
            talk.write(&[SKIP, CONVERT]);
        }
        talk.0.wait(Span::from_ms(wait));
    }
    let warm = Dial::new(-10.125);
    let mut desk = Desk::new(&talk, Some(4_700.0), &[(0, &warm)]);
    let looks = desk.looks(&talk);
    let said: Vec<_> = looks.chunks(73).collect();
    // As the datasheet has it from the factory, sum and all.
    let new = [0x50, 0x05, 0x4b, 0x46, 0x7f, 0xff, 0x0c, 0x10, 0x1c];
    for (n, said) in said.iter().enumerate() {
        assert!(!said[0], "nobody is there at {n}");
        let bytes = bytes(&said[1..]);
        if n < 2 {
            assert_eq!(bytes, new, "{n}");
        } else {
            // The example of the datasheet: -10.125 is FF5E.
            assert_eq!(bytes[..2], [0x5e, 0xff]);
        }
    }
    assert_eq!((desk.asked[0].answered(), desk.asked[0].too_soon()), (2, 1));
}

#[test]
fn with_nine_bits_it_measures_in_half_degrees_and_says_when_it_is_done() {
    let mut talk = talk();
    talk.reset();
    talk.write(&[SKIP, 0x4e, 30, 10, 0x1f]);
    talk.reset();
    talk.write(&[SKIP, CONVERT]);
    talk.read(1);
    talk.0.wait(Span::from_ms(93));
    talk.read(1);
    talk.0.wait(Span::from_ms(1));
    talk.read(1);
    talk.reset();
    talk.write(&[SKIP, READ]);
    talk.read(40);
    // Warmer than 30: it is found by who looks for alarms.
    talk.reset();
    talk.write(&[0xec]);
    talk.read(2);
    let warm = Dial::new(30.9);
    let mut desk = Desk::new(&talk, Some(4_700.0), &[(0, &warm)]);
    let looks = desk.looks(&talk);
    assert_eq!(looks[2..5], [false, false, true]);
    assert_eq!(bytes(&looks[6..46]), [0xe8, 0x01, 30, 10, 0x1f]);
    assert_eq!(looks[47..], [false, true]);
}

#[test]
fn what_it_was_told_to_keep_is_there_when_power_comes_back() {
    let mut first = talk();
    first.reset();
    first.write(&[SKIP, 0x4e, 1, 2, 0x3f]);
    first.reset();
    first.write(&[SKIP, 0x48]);
    first.read(1);
    first.0.wait(Span::from_ms(10));
    first.read(1);
    first.reset();
    // And this it is told and does not keep.
    first.write(&[SKIP, 0x4e, 8, 9, 0x7f]);
    first.0.wait(Span::from_ms(1));
    let cut = first.0.at;
    first.0.wait(Span::from_ms(5));
    first.reset();
    first.write(&[SKIP, READ]);
    first.read(40);
    let warm = Dial::new(20.0);
    let mut desk = Desk::new(&first, Some(4_700.0), &[(0, &warm)]);
    desk.bench.run_until(cut).unwrap();
    // A millisecond with the supply held at nothing.
    desk.bench.set_open(desk.short, false).unwrap();
    desk.bench.run_until(cut + Span::from_ms(1)).unwrap();
    desk.bench.set_open(desk.short, true).unwrap();
    let looks = desk.looks(&first);
    let last = &looks[looks.len() - 40..];
    assert_eq!(bytes(last), [0x50, 0x05, 1, 2, 0x3f]);
}

#[test]
fn many_on_a_wire_are_found_one_by_one_and_called_by_their_numbers() {
    let dials = [Dial::new(10.0), Dial::new(20.0), Dial::new(30.0)];
    let all = [(0, &dials[0]), (1, &dials[1]), (2, &dials[2])];
    // Each alone says its number.
    let mut alone = talk();
    alone.reset();
    alone.write(&[0x33]);
    alone.read(64);
    let names = all.map(|one| {
        let looks = Desk::new(&alone, Some(4_700.0), &[one]).looks(&alone);
        bytes(&looks[1..])
    });
    assert!(names.iter().all(|name| name[0] == 0x28), "{names:x?}");
    assert!(names[0] != names[1] && names[1] != names[2]);
    // Together each is found by going its way where they differ.
    let bit = |name: &[u8], n: usize| name[n / 8] >> (n % 8) & 1 == 1;
    for name in &names {
        let mut search = talk();
        search.reset();
        search.write(&[0xf0]);
        for n in 0..64 {
            search.read(2);
            search.bit(bit(name, n));
        }
        let looks = Desk::new(&search, Some(4_700.0), &all).looks(&search);
        let mut left: Vec<_> = names.iter().collect();
        for (n, said) in looks[1..].as_chunks().0.iter().enumerate() {
            let [a, not_a]: [bool; 2] = *said;
            let all_are = |one: bool| left.iter().all(|name| bit(name, n) == one);
            assert_eq!((a, not_a), (all_are(true), all_are(false)), "bit {n}");
            left.retain(|other| bit(other, n) == bit(name, n));
        }
        assert_eq!(left, [name]);
    }
    // All measure at once, and each says its own.
    let mut asks = talk();
    asks.reset();
    asks.write(&[SKIP, CONVERT]);
    asks.0.wait(Span::from_ms(750));
    for name in &names {
        asks.reset();
        asks.write(&[0x55]);
        asks.write(name);
        asks.write(&[READ]);
        asks.read(16);
    }
    let looks = Desk::new(&asks, Some(4_700.0), &all).looks(&asks);
    let said: Vec<_> = looks[1..].chunks(17).map(|one| bytes(&one[1..])).collect();
    assert_eq!(said, [[160, 0], [64, 1], [224, 1]]);
}

#[test]
fn with_no_resistor_nobody_is_there() {
    let mut talk = talk();
    talk.reset();
    talk.write(&[SKIP, READ]);
    talk.read(8);
    let warm = Dial::new(20.0);
    let mut desk = Desk::new(&talk, None, &[(0, &warm)]);
    desk.looks(&talk);
    assert_eq!(desk.asked[0].answered(), 0);
}
