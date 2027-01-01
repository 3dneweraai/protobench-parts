//! A PCF8574, as a sketch with no library sets its pins and reads them.

use protobench_contracts::{Drive, PinId, Span};

use crate::bus::{Desk, conforms, leg};
use crate::wires::Script;

const PINS: [&str; 8] = ["P0", "P1", "P2", "P3", "P4", "P5", "P6", "P7"];

fn desk() -> Desk {
    let mut desk = Desk::new("pcf8574", "VCC", 5.0, &[]);
    PINS.into_iter().for_each(|name| desk.put(name, 5.0));
    desk.pass(1);
    desk
}

fn out(desk: &Desk, name: &str) -> (f64, f64) {
    match desk.part.drives(leg("pcf8574", name)) {
        Drive::Source {
            voltage,
            resistance,
        } => (voltage.0, resistance.0),
        Drive::HighZ => panic!("{name} is let go"),
    }
}

fn rings(desk: &Desk) -> bool {
    desk.part.drives(PinId(12)) != Drive::HighZ
}

#[test]
fn a_byte_is_the_eight_pins() {
    let mut desk = desk();
    // They wake up, softly.
    for name in PINS {
        assert_eq!(out(&desk, name), (5.0, 47_000.0));
    }
    desk.write(&[0b1010_0110]);
    for (bit, name) in PINS.into_iter().enumerate() {
        let is_up = 0b1010_0110 >> bit & 1 == 1;
        let like = if is_up { (5.0, 47_000.0) } else { (0.0, 40.0) };
        assert_eq!(out(&desk, name), like, "{name}");
    }
    // Byte after byte, each counts at once.
    desk.write(&[0, 0xff, 0xfe]);
    assert_eq!(out(&desk, "P0"), (0.0, 40.0));
    assert_eq!(out(&desk, "P1"), (5.0, 47_000.0));
}

#[test]
fn it_reads_how_they_are_and_tells_of_a_change() {
    let mut desk = desk();
    assert_eq!(desk.read(), [0xff]);
    assert!(!rings(&desk));
    desk.put("P3", 0.0);
    desk.pass(1);
    assert!(rings(&desk));
    assert_eq!(desk.read(), [0xf7]);
    assert!(!rings(&desk));
    // Back as it was, nobody has anything to read.
    desk.put("P3", 5.0);
    desk.pass(1);
    assert!(rings(&desk));
    desk.put("P3", 0.0);
    desk.pass(1);
    assert!(!rings(&desk));
    // It tells only of those that read.
    desk.write(&[0xfe]);
    desk.put("P0", 0.0);
    desk.pass(1);
    assert!(!rings(&desk));
    assert_eq!(desk.answered(), 2);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x20, &[0x5a]);
    script.read(0x20, 2);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.read(0x20, 1);
    conforms("pcf8574", "VCC", &[], &script, cut);
    desk().twice(|desk| {
        desk.write(&[0x0f]);
        desk.read::<1>()
    });
}
