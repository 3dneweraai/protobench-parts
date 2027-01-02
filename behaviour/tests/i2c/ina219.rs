//! An INA219, as its libraries read it.

use protobench_contracts::Span;

use crate::bus::{Desk, conforms};
use crate::wires::Script;

/// One with so many volts before its resistor, and so many amperes in it.
fn desk(volts: f64, amperes: f64) -> Desk {
    let mut desk = Desk::new("ina219", "VCC", 5.0, &[]);
    through(&mut desk, volts, amperes);
    desk.pass(2);
    desk
}

fn through(desk: &mut Desk, volts: f64, amperes: f64) {
    desk.put("VIN+", volts);
    desk.put("VIN-", volts - 0.1 * amperes);
}

fn word(desk: &mut Desk, register: u8) -> u16 {
    u16::from_be_bytes(desk.from(register))
}

#[test]
fn it_says_the_volts_and_what_is_lost_on_its_resistor() {
    for (volts, amperes) in [(12.0, 0.5), (5.0, 0.0), (26.0, 3.2), (9.0, -1.0)] {
        let mut desk = desk(volts, amperes);
        let lost = f64::from(word(&mut desk, 1).cast_signed()) * 1e-5;
        assert!((lost - 0.1 * amperes).abs() < 1e-5, "{lost}");
        let bus = f64::from(word(&mut desk, 2) >> 3) * 0.004;
        assert!((bus - (volts - 0.1 * amperes)).abs() < 0.0041, "{bus}");
        // Nobody told it how to work the rest out yet.
        assert_eq!([word(&mut desk, 3), word(&mut desk, 4)], [0, 0]);
    }
}

/// As the library of Adafruit sets it: 0.1 mA a step, and 2 mW.
#[test]
fn it_works_out_the_current_and_the_power() {
    let mut desk = desk(12.0, 0.5);
    assert_eq!(word(&mut desk, 0), 0x399f);
    desk.write(&[5, 0x10, 0x00]);
    desk.write(&[0, 0x39, 0x9f]);
    desk.pass(2);
    assert_eq!(word(&mut desk, 4), 5_000);
    // 5,000 steps at 11.948 V.
    assert_eq!(word(&mut desk, 3), 2_987);
    through(&mut desk, 12.0, -0.25);
    desk.pass(2);
    assert_eq!(word(&mut desk, 4).cast_signed(), -2_500);
    // Its last bit does not count.
    desk.write(&[5, 0x10, 0x01]);
    assert_eq!(word(&mut desk, 5), 0x1000);
}

#[test]
fn it_goes_no_further_than_its_range() {
    let mut desk = desk(12.0, 3.0);
    // 40 mV at most, and then 16 V.
    desk.write(&[0, 0x01, 0x9f]);
    desk.pass(2);
    assert_eq!(word(&mut desk, 1), 4_000);
    through(&mut desk, 20.0, 0.0);
    desk.pass(2);
    assert_eq!(word(&mut desk, 2) >> 3, 4_000);
    // What does not fit is told.
    desk.write(&[0, 0x39, 0x9f]);
    desk.write(&[5, 0xff, 0xfe]);
    through(&mut desk, 20.0, 3.0);
    desk.pass(2);
    assert_eq!(word(&mut desk, 2) & 1, 1);
}

#[test]
fn told_to_measure_once_it_does_and_says_so() {
    let mut desk = desk(5.0, 0.1);
    // Both, once, and 128 times each, which takes 136 ms.
    desk.write(&[0, 0x3f, 0xfb]);
    assert_eq!(word(&mut desk, 2) & 2, 0);
    desk.pass(130);
    assert_eq!(word(&mut desk, 2) & 2, 0);
    desk.pass(10);
    assert_eq!(word(&mut desk, 2) & 2, 2);
    // Reading the watts takes note of it.
    word(&mut desk, 3);
    assert_eq!(word(&mut desk, 2) & 2, 0);
    through(&mut desk, 5.0, 1.0);
    desk.pass(200);
    assert_eq!(word(&mut desk, 1), 1_000);
    // At rest it keeps what it has, and begins again when told.
    desk.write(&[0, 0x80, 0x00]);
    assert_eq!(word(&mut desk, 0), 0x399f);
    desk.pass(2);
    assert_eq!(word(&mut desk, 1), 10_000);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x40, &[5, 0x10, 0x00]);
    script.write(0x40, &[2]);
    script.read(0x40, 2);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.write(0x40, &[0, 0x01, 0x9b]);
    script.wait(Span::from_ms(3));
    script.read(0x40, 2);
    conforms("ina219", "VCC", &[], &script, cut);
    desk(12.0, 0.3).twice(|desk| {
        desk.write(&[0, 0x01, 0x9b]);
        desk.pass(3);
        word(desk, 1)
    });
}
