//! An AHT20, as its libraries read it.

use protobench_contracts::Span;

use crate::bus::{Desk, conforms, ms};
use crate::wires::Script;

const MEASURE: [u8; 3] = [0xac, 0x33, 0x00];

fn desk(celsius: f64, humidity: f64) -> Desk {
    let mut desk = Desk::new(
        "aht20",
        "VIN",
        5.0,
        &[("celsius", celsius), ("humidity", humidity)],
    );
    desk.pass(40);
    desk
}

/// The degrees and the percent in seven bytes, by the sums of its datasheet.
fn air(said: [u8; 7]) -> [f64; 2] {
    let damp = u32::from_be_bytes([0, said[1], said[2], said[3]]) >> 4;
    let warm = u32::from_be_bytes([0, said[3] & 0x0f, said[4], said[5]]);
    let share = |read| f64::from(read) / 1_048_576.0;
    [share(warm) * 200.0 - 50.0, share(damp) * 100.0]
}

#[test]
fn what_it_says_is_the_air_it_is_in() {
    for (celsius, humidity) in [(25.0, 50.0), (-40.0, 0.0), (84.9, 99.9), (0.0, 12.3)] {
        let mut desk = desk(celsius, humidity);
        desk.write(&MEASURE);
        desk.pass(80);
        let said = desk.read();
        assert_eq!(said[0], 0x18);
        let [warm, damp] = air(said);
        assert!((warm - celsius).abs() < 0.001, "{warm}");
        assert!((damp - humidity).abs() < 0.001, "{damp}");
    }
}

#[test]
fn it_is_busy_for_as_long_as_it_measures() {
    let mut desk = desk(20.0, 40.0);
    // Nothing was measured yet, and it is ready to.
    assert_eq!(desk.read::<7>()[..6], [0x18, 0, 0, 0, 0, 0]);
    desk.write(&MEASURE);
    desk.pass(70);
    assert_eq!(desk.read(), [0x98]);
    desk.pass(10);
    assert_eq!(desk.read(), [0x18]);
    // It is read as it was, until it is told to measure again.
    let was = desk.read::<7>();
    desk.hand("celsius", 30.0);
    desk.pass(500);
    assert_eq!(desk.read::<7>(), was);
    desk.write(&MEASURE);
    desk.pass(80);
    assert!((air(desk.read())[0] - 30.0).abs() < 0.001);
    assert_eq!(desk.answered(), 6);
}

/// As the library of Adafruit begins.
#[test]
fn it_begins_again_when_told() {
    let mut desk = desk(20.0, 40.0);
    desk.write(&MEASURE);
    desk.pass(80);
    desk.write(&[0xba]);
    assert_eq!(desk.read(), [0x98]);
    desk.pass(20);
    desk.write(&[0xbe, 0x08, 0x00]);
    assert_eq!(desk.read(), [0x98]);
    desk.pass(10);
    assert_eq!(desk.read::<6>(), [0x18, 0, 0, 0, 0, 0]);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(30));
    script.write(0x38, &MEASURE);
    script.wait(Span::from_ms(80));
    script.read(0x38, 7);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(40));
    script.read(0x38, 7);
    let held = [("celsius", 21.5), ("humidity", 60.0)];
    conforms("aht20", "VIN", &held, &script, cut);
    desk(21.5, 60.0).twice(|desk| {
        desk.write(&MEASURE);
        desk.until(ms(200)).unwrap();
        desk.read::<7>()
    });
}
