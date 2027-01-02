//! A VL53L0X, by the registers its libraries go by.

use protobench_contracts::{Drive, Span};

use crate::bus::{Desk, conforms, leg};
use crate::wires::Script;

const HELD: [(&str, f64); 1] = [("millimeters", 200.0)];

/// As its libraries leave it: 33 ms for each, and a leg that is pulled low.
fn desk() -> Desk {
    let mut desk = Desk::new("vl53l0x", "VIN", 5.0, &HELD);
    desk.put("XSHUT", 5.0);
    desk.pass(2);
    desk.write(&[0x0a, 0x04]);
    desk.write(&[0x84, 0x00]);
    desk.write(&[0x01, 0xe8]);
    desk
}

fn rings(desk: &Desk) -> bool {
    desk.part.drives(leg("vl53l0x", "GPIO1")) != Drive::HighZ
}

/// Measures once, and answers how it went and how far that is.
fn once(desk: &mut Desk) -> (u8, u16) {
    desk.write(&[0x00, 0x01]);
    desk.pass(40);
    let said: [u8; 12] = desk.from(0x14);
    desk.write(&[0x0b, 0x01]);
    (said[0] >> 3 & 0xf, u16::from_be_bytes([said[10], said[11]]))
}

#[test]
fn it_says_who_it_is() {
    let mut desk = desk();
    assert_eq!(desk.from(0xc0), [0xee, 0xaa, 0x10]);
    // The detectors it compares with: five, of those with no hole before them.
    for told in [[0xff, 0x07], [0x94, 0x6b], [0x83, 0x00]] {
        desk.write(&told);
    }
    assert_eq!(desk.from(0x83), [1]);
    assert_eq!(desk.from(0x92), [5]);
    desk.write(&[0xff, 0x00]);
    // What nobody knows is kept.
    desk.write(&[0x67, 0x5a]);
    assert_eq!(desk.from(0x67), [0x5a]);
}

#[test]
fn what_it_says_is_how_far_it_is() {
    let mut desk = desk();
    for far in [30.0, 200.0, 1_234.0, 1_990.0] {
        desk.hand("millimeters", far);
        let (how, said) = once(&mut desk);
        assert_eq!(how, 11);
        assert!((f64::from(said) - far).abs() < 0.6, "{said} and not {far}");
    }
    // Too far, too little comes back, unless it is told to make do with less.
    desk.hand("millimeters", 2_400.0);
    assert_eq!(once(&mut desk), (9, 8_190));
    desk.write(&[0x44, 0x00, 0x0c]);
    assert_eq!(once(&mut desk), (11, 2_400));
}

#[test]
fn it_goes_on_by_itself_and_tells_of_each() {
    let mut desk = desk();
    desk.write(&[0x00, 0x02]);
    assert!(!rings(&desk));
    desk.pass(30);
    assert!(!rings(&desk));
    desk.pass(5);
    assert!(rings(&desk));
    assert_eq!(desk.from::<1>(0x13)[0] & 7, 4);
    desk.write(&[0x0b, 0x01]);
    assert!(!rings(&desk));
    desk.pass(34);
    assert!(rings(&desk));
    desk.write(&[0x0b, 0x01]);
    // Told to begin while it goes on, it stops.
    desk.write(&[0x00, 0x01]);
    desk.pass(100);
    assert!(!rings(&desk));
    // Every 100 ms: so many steps of a clock that has 0x450 in each.
    let steps = 100_u32 * 0x0450;
    let [a, b, c, d] = steps.to_be_bytes();
    desk.write(&[0x04, a, b, c, d]);
    desk.write(&[0x00, 0x04]);
    desk.pass(40);
    assert!(rings(&desk));
    desk.write(&[0x0b, 0x01]);
    desk.pass(90);
    assert!(!rings(&desk));
    desk.pass(10);
    assert!(rings(&desk));
}

#[test]
fn held_off_it_answers_nobody_and_forgets() {
    let mut desk = desk();
    desk.write(&[0x67, 0x5a]);
    desk.put("XSHUT", 0.0);
    desk.pass(1);
    assert_eq!(desk.read(), [0xff]);
    desk.put("XSHUT", 5.0);
    desk.pass(2);
    assert_eq!(desk.from(0x67), [0]);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x29, &[0x0a, 0x04]);
    script.write(0x29, &[0x00, 0x02]);
    script.wait(Span::from_ms(40));
    script.write(0x29, &[0x14]);
    script.read(0x29, 12);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.read(0x29, 2);
    conforms("vl53l0x", "VIN", &HELD, &script, cut);
    desk().twice(once);
}
