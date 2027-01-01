//! An SHT31, as its libraries read it.

use protobench_contracts::Span;

use crate::bus::{Desk, conforms};
use crate::wires::Script;

fn desk(celsius: f64, humidity: f64) -> Desk {
    let mut desk = Desk::new(
        "sht31",
        "VIN",
        5.0,
        &[("celsius", celsius), ("humidity", humidity)],
    );
    desk.pass(2);
    desk
}

/// The degrees and the percent in six bytes, by the sums of its datasheet.
fn air([a, b, _, c, d, _]: [u8; 6]) -> [f64; 2] {
    let share = |high, low| f64::from(u16::from_be_bytes([high, low])) / 65_535.0;
    [share(a, b) * 175.0 - 45.0, share(c, d) * 100.0]
}

#[test]
fn what_it_says_is_the_air_it_is_in() {
    for (celsius, humidity) in [(25.0, 50.0), (-40.0, 0.0), (125.0, 100.0), (0.0, 12.3)] {
        let mut desk = desk(celsius, humidity);
        desk.write(&[0x24, 0x00]);
        desk.pass(15);
        let [warm, damp] = air(desk.read());
        assert!((warm - celsius).abs() < 0.002, "{warm}");
        assert!((damp - humidity).abs() < 0.001, "{damp}");
        // It is said once.
        assert_eq!(desk.read(), [0xff; 6]);
    }
}

#[test]
fn asked_too_soon_it_has_nothing_to_say() {
    let mut desk = desk(25.0, 50.0);
    desk.write(&[0x24, 0x00]);
    desk.pass(5);
    assert_eq!(desk.read(), [0xff; 6]);
    desk.pass(10);
    assert!((air(desk.read())[0] - 25.0).abs() < 0.002);
    let asked = desk.part.works().asked().unwrap();
    assert_eq!((asked.answered(), asked.too_soon()), (1, 1));
}

#[test]
fn it_goes_on_by_itself_until_it_is_stopped() {
    let mut desk = desk(25.0, 50.0);
    // Ten times a second.
    desk.write(&[0x27, 0x37]);
    desk.pass(20);
    for celsius in [25.0, 30.0, 35.0] {
        desk.write(&[0xe0, 0x00]);
        assert!((air(desk.read())[0] - celsius).abs() < 0.002);
        desk.write(&[0xe0, 0x00]);
        assert_eq!(desk.read(), [0xff; 6]);
        desk.hand("celsius", celsius + 5.0);
        desk.pass(100);
    }
    desk.write(&[0x30, 0x93]);
    desk.write(&[0xe0, 0x00]);
    desk.read::<6>();
    desk.pass(200);
    desk.write(&[0xe0, 0x00]);
    assert_eq!(desk.read(), [0xff; 6]);
}

#[test]
fn it_says_how_it_is() {
    let mut desk = desk(25.0, 50.0);
    let mut how = |told: &[u8]| {
        if !told.is_empty() {
            desk.write(told);
        }
        desk.write(&[0xf3, 0x2d]);
        let [high, low, check] = desk.read();
        assert_eq!(
            check,
            if [high, low] == [0x80, 0x10] {
                0xe1
            } else {
                check
            }
        );
        u16::from_be_bytes([high, low])
    };
    // It began, and nobody took note yet.
    assert_eq!(how(&[]), 0x8010);
    assert_eq!(how(&[0x30, 0x41]), 0);
    assert_eq!(how(&[0x30, 0x6d]), 0x2000);
    assert_eq!(how(&[0x30, 0x66]), 0);
    assert_eq!(how(&[0x30, 0xa2]), 0x8010);
    let refused = desk.tries(&[0x61, 0x1d]);
    assert!(format!("{refused:?}").contains("limits"));
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x44, &[0x27, 0x21]);
    script.wait(Span::from_ms(150));
    script.write(0x44, &[0xe0, 0x00]);
    script.read(0x44, 6);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.write(0x44, &[0x24, 0x00]);
    script.wait(Span::from_ms(20));
    script.read(0x44, 6);
    let held = [("celsius", 21.5), ("humidity", 60.0)];
    conforms("sht31", "VIN", &held, &script, cut);
    desk(21.5, 60.0).twice(|desk| {
        desk.write(&[0x2c, 0x06]);
        desk.pass(20);
        desk.read::<6>()
    });
}
