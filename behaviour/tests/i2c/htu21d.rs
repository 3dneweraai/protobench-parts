//! An HTU21D, as its libraries read it.

use protobench_contracts::Span;

use crate::bus::{Desk, conforms};
use crate::wires::Script;

const WARM: u8 = 0xf3;
const DAMP: u8 = 0xf5;

fn desk(celsius: f64, humidity: f64) -> Desk {
    let held = [("celsius", celsius), ("humidity", humidity)];
    let mut desk = Desk::new("htu21d", "VIN", 5.0, &held);
    desk.pass(16);
    desk
}

/// The number in three bytes, without the two bits that are not of it.
fn number([high, low, _]: [u8; 3]) -> f64 {
    f64::from(u16::from_be_bytes([high, low & 0xfc]))
}

fn celsius(said: [u8; 3]) -> f64 {
    number(said) * 175.72 / 65_536.0 - 46.85
}

fn percent(said: [u8; 3]) -> f64 {
    number(said) * 125.0 / 65_536.0 - 6.0
}

#[test]
fn what_it_says_is_the_air_it_is_in() {
    for (warm, damp) in [(25.0, 50.0), (-40.0, 0.0), (125.0, 100.0), (0.0, 12.3)] {
        let mut desk = desk(warm, damp);
        desk.write(&[WARM]);
        desk.pass(50);
        let said = desk.read();
        assert!((celsius(said) - warm).abs() < 0.011, "{}", celsius(said));
        assert_eq!(said[1] & 3, 0);
        desk.write(&[DAMP]);
        desk.pass(16);
        let said = desk.read();
        assert!((percent(said) - damp).abs() < 0.031, "{}", percent(said));
        assert_eq!(said[1] & 3, 2);
        // With the clock held it is there at once.
        desk.write(&[0xe3]);
        assert!((celsius(desk.read()) - warm).abs() < 0.011);
    }
}

#[test]
fn it_answers_nobody_while_it_measures() {
    let mut desk = desk(25.0, 50.0);
    desk.write(&[WARM]);
    assert!(!desk.is_there(true) && !desk.is_there(false));
    desk.pass(43);
    assert!(!desk.is_there(true));
    desk.pass(2);
    assert!((celsius(desk.read()) - 25.0).abs() < 0.011);
    let asked = desk.part.works().asked().unwrap();
    assert_eq!((asked.answered(), asked.too_soon()), (1, 2));
    // It begins again in 15 ms.
    desk.write(&[0xfe]);
    desk.pass(14);
    assert!(!desk.is_there(false));
    desk.pass(2);
    assert!(desk.is_there(false));
}

#[test]
fn less_finely_is_faster() {
    let mut desk = desk(25.0, 50.0);
    assert_eq!(desk.from(0xe7), [0x02]);
    for (told, bits, ms) in [(0x03, 12, 11), (0x82, 13, 22), (0x83, 11, 6)] {
        // What is not its to write stays as it was.
        desk.write(&[0xe6, told | 0x38]);
        assert_eq!(desk.from(0xe7), [told]);
        desk.write(&[WARM]);
        desk.pass(ms - 1);
        assert!(!desk.is_there(true), "{bits} bits");
        desk.pass(2);
        let said = desk.read::<3>();
        let all = u16::from_be_bytes([said[0], said[1]]);
        assert_eq!(all.trailing_zeros(), 16 - bits, "{all:#x}");
        let step = 175.72 / f64::from(1 << bits);
        assert!((celsius(said) - 25.0).abs() <= step, "{}", celsius(said));
    }
}

#[test]
fn it_says_who_it_is() {
    let mut desk = desk(25.0, 50.0);
    desk.write(&[0xfa, 0x0f]);
    assert_eq!(desk.read::<8>()[0], 0);
    desk.write(&[0xfc, 0xc9]);
    let said = desk.read::<6>();
    assert_eq!((said[0], [said[3], said[4]]), (0x32, *b"HT"));
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(20));
    script.write(0x40, &[WARM]);
    script.wait(Span::from_ms(10));
    script.read(0x40, 3);
    script.wait(Span::from_ms(40));
    script.read(0x40, 3);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(30));
    script.write(0x40, &[DAMP]);
    script.wait(Span::from_ms(20));
    script.read(0x40, 3);
    let held = [("celsius", 21.5), ("humidity", 60.0)];
    conforms("htu21d", "VIN", &held, &script, cut);
    desk(21.5, 60.0).twice(|desk| {
        desk.write(&[WARM]);
        desk.pass(50);
        desk.read::<3>()
    });
}
