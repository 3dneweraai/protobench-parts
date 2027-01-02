//! A BH1750, as its libraries read it.

use protobench_contracts::Span;

use crate::bus::{Desk, conforms};
use crate::wires::Script;

fn desk(lux: f64) -> Desk {
    let mut desk = Desk::new("bh1750", "VCC", 5.0, &[("lux", lux)]);
    desk.pass(2);
    desk
}

fn counts(desk: &mut Desk) -> u16 {
    u16::from_be_bytes(desk.read())
}

#[test]
fn what_it_says_is_the_light_it_is_in() {
    for (lux, told, wait, said) in [
        (100.0, 0x10, 130, 120),
        (100.0, 0x11, 130, 240),
        (100.0, 0x13, 20, 120),
        (0.5, 0x11, 130, 1),
        (54_612.5, 0x10, 130, 65_535),
        (100_000.0, 0x10, 130, 65_535),
        (0.0, 0x20, 130, 0),
    ] {
        let mut desk = desk(lux);
        desk.write(&[told]);
        desk.pass(wait);
        assert_eq!(counts(&mut desk), said, "{lux} lx, told {told:#x}");
    }
}

#[test]
fn read_too_soon_it_says_what_was_there_before() {
    let mut desk = desk(200.0);
    desk.write(&[0x10]);
    desk.pass(100);
    assert_eq!(counts(&mut desk), 0);
    desk.pass(30);
    assert_eq!(counts(&mut desk), 240);
    desk.hand("lux", 300.0);
    desk.pass(130);
    assert_eq!(counts(&mut desk), 360);
    // Once is once, and then it rests.
    desk.write(&[0x20]);
    desk.pass(130);
    desk.hand("lux", 0.0);
    desk.pass(500);
    assert_eq!(counts(&mut desk), 360);
    // It forgets only while it is on.
    desk.write(&[0x07]);
    assert_eq!(counts(&mut desk), 360);
    desk.write(&[0x01]);
    desk.write(&[0x07]);
    assert_eq!(counts(&mut desk), 0);
    assert_eq!(desk.answered(), 6);
}

/// As a sketch reads the sun, which is too much for it otherwise: 31 is the
/// least its window can be open for.
#[test]
fn a_shorter_window_measures_more_light_and_sooner() {
    let mut desk = desk(100_000.0);
    desk.write(&[0x40]);
    desk.write(&[0x7f]);
    desk.write(&[0x10]);
    desk.pass(55);
    let lux = f64::from(counts(&mut desk)) / 1.2 * 69.0 / 31.0;
    assert!((lux - 100_000.0).abs() < 2.0, "{lux}");
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x23, &[0x10]);
    script.wait(Span::from_ms(130));
    script.read(0x23, 2);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.write(0x23, &[0x23]);
    script.wait(Span::from_ms(20));
    script.read(0x23, 2);
    conforms("bh1750", "VCC", &[("lux", 400.0)], &script, cut);
    desk(50.0).twice(|desk| {
        desk.write(&[0x21]);
        desk.pass(130);
        counts(desk)
    });
}
