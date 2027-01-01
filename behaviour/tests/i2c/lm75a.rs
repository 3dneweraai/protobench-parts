//! An LM75A, as its libraries read it and as its OS leg tells.

use protobench_contracts::{Drive, Span};

use crate::bus::{Desk, conforms};
use crate::wires::Script;

fn desk(celsius: f64) -> Desk {
    let mut desk = Desk::new("lm75a", "VCC", 5.0, &[("celsius", celsius)]);
    desk.pass(20);
    desk
}

/// Whether OS is pulled low.
fn is_low(desk: &Desk) -> bool {
    let last = desk.did.last();
    last.is_some_and(|(_, _, drive)| *drive != Drive::HighZ)
}

#[test]
fn what_it_says_is_how_warm_it_is() {
    for celsius in [25.0, 25.125, -0.125, -55.0, 125.0, 0.0] {
        let mut desk = desk(celsius);
        let said = i16::from_be_bytes(desk.from(0)) >> 5;
        assert_eq!(f64::from(said) / 8.0, celsius);
        // It goes on with the same register.
        assert_eq!(i16::from_be_bytes(desk.read()) >> 5, said);
    }
    // To an eighth of a degree.
    assert_eq!(desk(25.07).from(0), [0x19, 0x20]);
}

#[test]
fn it_has_its_limits_and_keeps_others() {
    let mut desk = desk(25.0);
    assert_eq!(desk.from(1), [0]);
    assert_eq!(desk.from(2), [75, 0]);
    assert_eq!(desk.from(3), [80, 0]);
    desk.write(&[3, 30, 0xff]);
    desk.write(&[2, 0xff, 0x80]);
    assert_eq!(desk.from(3), [30, 0x80]);
    assert_eq!(desk.from(2), [0xff, 0x80]);
    // One whose power went has its own again.
    desk.put("VCC", 0.0);
    desk.pass(1);
    desk.put("VCC", 5.0);
    assert_eq!(desk.from(3), [80, 0]);
}

/// As a thermostat: from the one limit until the other.
#[test]
fn its_leg_tells_of_too_much_until_it_is_cool_enough() {
    let mut desk = desk(25.0);
    desk.write(&[3, 30, 0]);
    desk.write(&[2, 28, 0]);
    for (celsius, tells) in [(30.0, false), (30.5, true), (29.0, true), (27.5, false)] {
        desk.hand("celsius", celsius);
        desk.pass(110);
        assert_eq!(is_low(&desk), tells, "at {celsius}");
    }
    // Told so, it is high that tells.
    desk.write(&[1, 0x04]);
    assert!(is_low(&desk));
    desk.hand("celsius", 31.0);
    desk.pass(110);
    assert!(!is_low(&desk));
}

/// To wake a board: told once of too much, and once of enough.
#[test]
fn its_leg_can_tell_until_somebody_reads() {
    let mut desk = desk(25.0);
    desk.write(&[3, 30, 0]);
    desk.write(&[2, 28, 0]);
    // And only after twice in a row.
    desk.write(&[1, 0x0a]);
    desk.hand("celsius", 40.0);
    desk.pass(100);
    assert!(!is_low(&desk));
    desk.pass(100);
    assert!(is_low(&desk));
    desk.from::<2>(0);
    assert!(!is_low(&desk));
    desk.pass(500);
    assert!(!is_low(&desk));
    desk.hand("celsius", 20.0);
    desk.pass(200);
    assert!(is_low(&desk));
    desk.from::<2>(0);
    assert!(!is_low(&desk));
}

#[test]
fn at_rest_it_keeps_the_last() {
    let mut desk = desk(25.0);
    desk.write(&[1, 1]);
    desk.hand("celsius", 50.0);
    desk.pass(500);
    assert_eq!(desk.from(0), [25, 0]);
    desk.write(&[1, 0]);
    desk.pass(12);
    assert_eq!(desk.from(0), [50, 0]);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x48, &[3, 20, 0]);
    script.write(0x48, &[2, 10, 0]);
    script.wait(Span::from_ms(150));
    script.write(0x48, &[0]);
    script.read(0x48, 2);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(130));
    script.read(0x48, 2);
    conforms("lm75a", "VCC", &[("celsius", 21.5)], &script, cut);
    desk(85.0).twice(|desk| {
        desk.pass(300);
        desk.from::<2>(0)
    });
}
