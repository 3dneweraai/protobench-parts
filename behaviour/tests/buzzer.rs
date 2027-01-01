//! What the buzzer is given, and the note it is.

use behaviour::{Buzzer, Coded, Tone};
use protobench_contracts::{Engine, Input, PinId, Span, Time, Volt};

fn us(us: u64) -> Time {
    Time::ZERO + Span::from_us(us)
}

fn pin(ear: &mut Coded, pin: PinId, at: Time, volts: f64) {
    let voltage = Some(Volt(volts));
    ear.apply(at, Input::Pin { pin, voltage }).unwrap();
}

/// A square wave on the plus leg from `from`, `half` microseconds up and
/// as long down, `turns` times.
fn square(ear: &mut Coded, from: u64, half: u64, turns: u64, volts: f64) {
    for turn in 0..turns {
        pin(ear, Buzzer::PLUS, us(from + turn * half * 2), volts);
        pin(ear, Buzzer::PLUS, us(from + turn * half * 2 + half), 0.0);
    }
}

#[test]
fn the_note_is_how_often_the_voltage_goes_up() {
    let tone = Tone::new();
    let mut ear = Buzzer::new(&tone);
    assert_eq!((tone.rises(), tone.hertz(us(0))), (0, None));
    // The A above middle C: 440 times a second, 2272.7 µs a turn.
    square(&mut ear, 1_000, 1_136, 10, 1.9);
    assert_eq!(tone.rises(), 10);
    let end = us(1_000 + 20 * 1_136);
    let hertz = tone.hertz(end).unwrap();
    assert!((hertz - 440.14).abs() < 0.01, "{hertz}");
    assert!((tone.swing() - 1.9).abs() < 1e-9);
    // Once the next turn is late by as long again, it is silent.
    assert!(tone.hertz(end + Span::from_us(2_272)).is_some());
    assert_eq!(tone.hertz(end + Span::from_us(2_274)), None);
    // An octave up, right from its second turn.
    square(&mut ear, 100_000, 568, 2, 1.9);
    let hertz = tone.hertz(us(102_000)).unwrap();
    assert!((hertz - 880.28).abs() < 0.01, "{hertz}");
}

#[test]
fn one_push_is_no_note_and_neither_is_what_ticks() {
    let tone = Tone::new();
    let mut ear = Buzzer::new(&tone);
    // Held up and let down, once: a click.
    square(&mut ear, 0, 500_000, 1, 5.0);
    assert_eq!((tone.rises(), tone.hertz(us(500_000))), (1, None));
    // Ten times a second is ticks, not a note.
    square(&mut ear, 1_000_000, 50_000, 5, 5.0);
    assert_eq!((tone.rises(), tone.hertz(us(1_450_000))), (6, None));
    // Twenty-five is the lowest of notes.
    square(&mut ear, 2_000_000, 20_000, 3, 5.0);
    let hertz = tone.hertz(us(2_100_000)).unwrap();
    assert!((hertz - 25.0).abs() < 1e-6, "{hertz}");
}

#[test]
fn what_barely_moves_does_not_count_and_either_leg_may_move() {
    let tone = Tone::new();
    let mut ear = Buzzer::new(&tone);
    // A ripple of 40 mV.
    square(&mut ear, 0, 500, 20, 0.04);
    assert_eq!(tone.rises(), 0);
    // The plus on 5 V and the minus pulled down and let go, as with a
    // transistor under it: it goes up when the minus goes down.
    pin(&mut ear, Buzzer::PLUS, us(20_000), 5.0);
    pin(&mut ear, Buzzer::MINUS, us(20_000), 5.0);
    let before = tone.rises();
    for turn in 0..4 {
        pin(&mut ear, Buzzer::MINUS, us(21_000 + turn * 1_000), 0.2);
        pin(&mut ear, Buzzer::MINUS, us(21_500 + turn * 1_000), 5.0);
    }
    assert_eq!(tone.rises() - before, 4);
    assert!((tone.swing() - 4.8).abs() < 1e-9);
    assert!((tone.hertz(us(25_000)).unwrap() - 1_000.0).abs() < 1e-6);
    // It rises in two steps: still one turn.
    pin(&mut ear, Buzzer::MINUS, us(30_000), 2.5);
    pin(&mut ear, Buzzer::MINUS, us(30_010), 0.2);
    assert_eq!(tone.rises() - before, 5);
    ear.reset();
    assert_eq!((tone.rises(), tone.swing()), (0, 0.0));
}
