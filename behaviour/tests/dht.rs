//! The sensors of temperature and humidity on a bench, each with the
//! resistor that pulls its wire up and somebody who asks.

mod wires;

use behaviour::{Dht, Dial};
use protobench_contracts::{Ohm, Span, Time, Volt};
use protobench_core::{Bench, NetId};
use protobench_parts::{Asked, Load};
use wires::{Master, Script};

/// A sensor, what pulls its wire up, and who asks: an open drain that holds
/// the wire low when told to.
struct Desk {
    bench: Bench,
    data: NetId,
    warm: Dial,
    asked: Asked,
}

impl Desk {
    /// Asked at each of these times, with the wire held low for `held`.
    fn new(id: &str, pull_up: Option<f64>, asks: &[(Time, Span)]) -> Self {
        let mut script = Script::default();
        for (at, held) in asks {
            script.moves.push((*at, 0, true));
            script.moves.push((*at + *held, 0, false));
        }
        let mut bench = Bench::new();
        let (warm, damp) = (Dial::new(23.4), Dial::new(56.7));
        let dht = Dht::new(id, warm.clone(), damp);
        let asked = dht.works().asked().unwrap().clone();
        let dht = bench.add(dht);
        let master = bench.add(Master::new(&script));
        let [ground, supply, data] = ["GND", "5V", "DATA"].map(|name| bench.net(name));
        for (net, pin) in [(ground, Dht::GND), (supply, Dht::VCC), (data, Dht::DATA)] {
            bench.connect(net, dht, pin).unwrap();
        }
        bench.connect(data, master, Master::SDA).unwrap();
        let mut loads = vec![(ground, 0.0, 0.05), (supply, 5.0, 0.05)];
        loads.extend(pull_up.map(|ohms| (data, 5.0, ohms)));
        for (net, volts, ohms) in loads {
            let load = bench.add(Load::new(Volt(volts), Ohm(ohms)));
            bench.connect(net, load, Load::PIN).unwrap();
        }
        Self {
            bench,
            data,
            warm,
            asked,
        }
    }

    fn volts(&self) -> f64 {
        self.bench.voltage(self.data).map_or(0.0, |v| v.0)
    }

    /// Waits for the wire to be up, or down, from `at` on: when it is, or
    /// `None` if it takes too long.
    fn until(&mut self, mut at: Time, up: bool) -> Option<Time> {
        for _ in 0..400 {
            self.bench.run_until(at).unwrap();
            if (self.volts() > 2.5) == up {
                return Some(at);
            }
            at = at + Span::from_us(1);
        }
        None
    }

    /// The bits of an answer, read as a program reads them: where the wire
    /// is, 40 µs after it goes up.
    fn bits(&mut self, from: Time) -> Option<Vec<u8>> {
        // It says it heard: low, up, and low again.
        let at = self.until(from, false)?;
        let at = self.until(at, true)?;
        let mut at = self.until(at, false)?;
        let mut bits = Vec::new();
        for _ in 0..40 {
            at = self.until(at, true)? + Span::from_us(40);
            self.bench.run_until(at).unwrap();
            let one = self.volts() > 2.5;
            bits.push(u8::from(one));
            if one {
                at = self.until(at, false)?;
            }
        }
        Some(bits)
    }

    /// The bytes that come after the wire is let go at `from`: none when
    /// the sensor does not answer.
    fn read(&mut self, from: Time) -> Vec<u8> {
        let bits = self.bits(from).unwrap_or_default();
        let byte = |bits: &[u8; 8]| bits.iter().fold(0, |byte, bit| byte << 1 | bit);
        bits.as_chunks().0.iter().map(byte).collect()
    }
}

fn ms(ms: u64) -> Time {
    Time::ZERO + Span::from_ms(ms)
}

#[test]
fn a_dht11_answers_with_whole_numbers_and_their_sum() {
    let held = Span::from_ms(18);
    let mut desk = Desk::new("dht11", Some(10_000.0), &[(ms(1_100), held)]);
    // Until it is asked the wire is up, by the resistor alone.
    desk.bench.run_until(ms(1_000)).unwrap();
    assert!((desk.volts() - 5.0).abs() < 1e-6, "{}", desk.volts());
    assert_eq!(desk.read(ms(1_118)), [57, 0, 23, 0, 80]);
    assert_eq!(desk.asked.answered(), 1);
    // Then it lets the wire go.
    desk.bench.run_until(ms(1_130)).unwrap();
    assert!((desk.volts() - 5.0).abs() < 1e-6, "{}", desk.volts());
}

#[test]
fn a_dht22_answers_with_tenths_and_says_the_same_until_it_measures_again() {
    let held = Span::from_ms(1);
    let asks = [(ms(1_100), held), (ms(2_000), held), (ms(3_200), held)];
    let mut desk = Desk::new("dht22", Some(4_700.0), &asks);
    // 56.7 % is 567, and 23.4 °C is 234: each in two bytes.
    let first = [0x02, 0x37, 0x00, 0xea, 0x23];
    assert_eq!(desk.read(ms(1_101)), first);
    desk.warm.set(-12.5);
    assert_eq!(desk.read(ms(2_001)), first);
    assert_eq!(desk.read(ms(3_201)), [0x02, 0x37, 0x80, 0x7d, 0x36]);
    assert_eq!(desk.asked.answered(), 3);
}

#[test]
fn it_pulls_the_wire_down_hard_enough_to_be_read() {
    let held = Span::from_ms(18);
    let mut desk = Desk::new("dht11", Some(10_000.0), &[(ms(1_100), held)]);
    // 60 µs after the wire is let go, it is the sensor that holds it: 100 Ω
    // against the 10 kΩ that pull up.
    desk.bench.run_until(ms(1_118) + Span::from_us(60)).unwrap();
    let low = 5.0 * 100.0 / 10_100.0;
    assert!((desk.volts() - low).abs() < 1e-6, "{}", desk.volts());
}

#[test]
fn with_no_resistor_to_pull_the_wire_up_nothing_is_heard() {
    let held = Span::from_ms(18);
    let mut desk = Desk::new("dht11", None, &[(ms(1_100), held)]);
    assert_eq!(desk.read(ms(1_118)), [0_u8; 0]);
    assert_eq!(desk.asked.answered(), 0);
}

#[test]
fn asked_too_briefly_or_too_early_it_stays_quiet_and_counts_it() {
    let asks = [(ms(500), Span::from_ms(18)), (ms(1_100), Span::from_ms(5))];
    let mut desk = Desk::new("dht11", Some(10_000.0), &asks);
    assert_eq!(desk.read(ms(518)), [0_u8; 0]);
    assert_eq!(desk.read(ms(1_105)), [0_u8; 0]);
    let asked = &desk.asked;
    assert_eq!(
        (asked.answered(), asked.too_soon(), asked.too_short()),
        (0, 1, 1)
    );
}
