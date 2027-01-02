//! An ADS1115, as its libraries read it and as its ALRT leg tells.

use protobench_contracts::{Drive, Span, Time};

use crate::bus::{Desk, conforms, leg};
use crate::wires::Script;

fn desk() -> Desk {
    let mut desk = Desk::new("ads1115", "VDD", 5.0, &[]);
    desk.pass(2);
    desk
}

/// Tells it what to do, as its libraries do: once, 128 times a second.
fn told(input: u16, range: u16) -> [u8; 3] {
    let [high, low] = (0x8000 | input << 12 | range << 9 | 0x0183).to_be_bytes();
    [1, high, low]
}

fn measured(desk: &mut Desk) -> i16 {
    i16::from_be_bytes(desk.from(0))
}

/// Whether ALRT is pulled low.
fn is_low(desk: &Desk) -> bool {
    let last = desk.did.last();
    last.is_some_and(|(_, _, drive)| *drive != Drive::HighZ)
}

#[test]
fn what_it_says_is_the_voltage_of_its_input() {
    let mut desk = desk();
    for (name, volts) in [("A0", 3.3), ("A1", 1.25), ("A2", 0.0), ("A3", 5.0)] {
        desk.put(name, volts);
    }
    for (input, range, most, volts) in [
        (4, 0, 6.144, 3.3),
        (5, 1, 4.096, 1.25),
        (5, 2, 2.048, 1.25),
        (6, 5, 0.256, 0.0),
        (7, 0, 6.144, 5.0),
        // Too much for the range is as much as there is.
        (7, 2, 2.048, 2.048),
        // One less another, which may be below nothing.
        (0, 1, 4.096, 2.05),
        (1, 1, 4.096, -1.7),
        (2, 1, 4.096, -3.75),
        (3, 0, 6.144, -5.0),
    ] {
        desk.write(&told(input, range));
        desk.pass(8);
        let said = f64::from(measured(&mut desk)) * most / 32_768.0;
        assert!(
            (said - volts).abs() < most / 15_000.0,
            "{said} and not {volts}"
        );
    }
}

#[test]
fn it_says_while_it_measures() {
    let mut desk = desk();
    assert_eq!(desk.from(1), [0x85, 0x83]);
    desk.put("A0", 1.0);
    desk.write(&told(4, 1));
    assert_eq!(desk.from(1), [0x43, 0x83]);
    desk.pass(7);
    assert_eq!(measured(&mut desk), 0);
    desk.pass(1);
    assert_eq!(desk.from(1), [0xc3, 0x83]);
    assert_eq!(measured(&mut desk), 8_000);
    // Once is once.
    desk.put("A0", 2.0);
    desk.pass(100);
    assert_eq!(measured(&mut desk), 8_000);
    // Over and over, 860 times a second.
    desk.write(&[1, 0x42, 0xe3]);
    desk.pass(2);
    assert_eq!(measured(&mut desk), 16_000);
    desk.put("A0", 0.5);
    desk.pass(2);
    assert_eq!(measured(&mut desk), 4_000);
}

/// As the library of Adafruit watches one input.
#[test]
fn its_leg_tells_past_a_limit() {
    let mut desk = desk();
    // Above 2 V, and until below 1 V: 860 times a second, after one.
    desk.write(&[3, 0x3e, 0x80]);
    desk.write(&[2, 0x1f, 0x40]);
    desk.write(&[1, 0x42, 0xe0]);
    for (volts, tells) in [(1.5, false), (2.1, true), (1.5, true), (0.9, false)] {
        desk.put("A0", volts);
        desk.pass(3);
        assert_eq!(is_low(&desk), tells, "at {volts} V");
    }
    // Until somebody reads it.
    desk.write(&[1, 0x42, 0xe4]);
    desk.put("A0", 3.0);
    desk.pass(3);
    desk.put("A0", 0.0);
    desk.pass(3);
    assert!(is_low(&desk));
    measured(&mut desk);
    assert!(!is_low(&desk));
}

/// As a sketch waits for a measure with an interrupt.
#[test]
fn its_leg_tells_that_a_measure_is_there() {
    let mut desk = desk();
    desk.write(&[3, 0x80, 0]);
    desk.write(&[2, 0, 0]);
    desk.write(&[1, 0x42, 0xe0]);
    desk.did.clear();
    desk.pass(4);
    let alert = leg("ads1115", "ALRT");
    let fell: Vec<Time> = desk
        .did
        .iter()
        .filter(|(_, pin, drive)| *pin == alert && *drive != Drive::HighZ)
        .map(|(at, ..)| *at)
        .collect();
    assert_eq!(fell.len(), 3);
    let between = fell[1] - fell[0];
    assert!((Span::from_us(1_162)..=Span::from_us(1_163)).contains(&between));
    let rose = desk.did.iter().find(|(at, ..)| *at > fell[0]).unwrap();
    assert_eq!(rose.0 - fell[0], Span::from_us(8));
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x48, &[3, 0x80, 0]);
    script.write(0x48, &[2, 0, 0]);
    script.write(0x48, &[1, 0x42, 0xe0]);
    script.wait(Span::from_ms(4));
    script.write(0x48, &[0]);
    script.read(0x48, 2);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.read(0x48, 2);
    conforms("ads1115", "VDD", &[], &script, cut);
    desk().twice(|desk| {
        desk.put("A1", 2.5);
        desk.write(&told(5, 1));
        desk.pass(8);
        measured(desk)
    });
}
