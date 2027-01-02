//! An MCP4725, as its libraries set it and read it back.

use protobench_contracts::{Drive, Span};

use crate::bus::{Desk, conforms, leg};
use crate::wires::Script;

fn desk() -> Desk {
    let mut desk = Desk::new("mcp4725", "VCC", 5.0, &[]);
    desk.pass(2);
    desk
}

/// What OUT gives: how many volts, and by how many ohms.
fn out(desk: &Desk) -> (f64, f64) {
    match desk.part.drives(leg("mcp4725", "OUT")) {
        Drive::Source {
            voltage,
            resistance,
        } => (voltage.0, resistance.0),
        Drive::HighZ => panic!("OUT is let go"),
    }
}

fn is_at(desk: &Desk, volts: f64) {
    let (at, ohms) = out(desk);
    assert!((at - volts).abs() < 1e-9, "{at} V and not {volts}");
    assert!((ohms - 1.0).abs() < 1e-9);
}

#[test]
fn a_number_is_a_voltage() {
    let mut desk = desk();
    is_at(&desk, 2.5);
    // The short way, and another number after the first.
    desk.write(&[0x0f, 0xff, 0x04, 0x00]);
    is_at(&desk, 1.25);
    desk.write(&[0x0f, 0xff]);
    is_at(&desk, 5.0 * 4_095.0 / 4_096.0);
    // As the library of Adafruit does.
    desk.write(&[0x40, 0x20, 0x00]);
    is_at(&desk, 0.625);
    // It goes by its supply.
    desk.put("VCC", 3.3);
    desk.pass(1);
    is_at(&desk, 3.3 / 8.0);
}

#[test]
fn what_it_keeps_is_there_when_power_comes() {
    let mut desk = desk();
    assert_eq!(desk.read(), [0xc0, 0x80, 0x00, 0x08, 0x00]);
    desk.write(&[0x60, 0x40, 0x00]);
    is_at(&desk, 1.25);
    assert_eq!(desk.read::<5>()[0], 0x40);
    // Meanwhile it takes no order.
    desk.write(&[0x40, 0xff, 0xf0]);
    is_at(&desk, 1.25);
    desk.pass(26);
    assert_eq!(desk.read(), [0xc0, 0x40, 0x00, 0x04, 0x00]);
    desk.write(&[0x40, 0xff, 0xf0]);
    desk.put("VCC", 0.0);
    desk.pass(5);
    desk.put("VCC", 5.0);
    desk.pass(1);
    is_at(&desk, 1.25);
}

#[test]
fn at_rest_it_holds_its_output_to_the_ground() {
    let mut desk = desk();
    for (told, ohms) in [(0x10, 1_000.0), (0x20, 100_000.0), (0x30, 500_000.0)] {
        desk.write(&[told, 0x00]);
        assert_eq!(out(&desk), (0.0, ohms));
    }
    desk.write(&[0x42, 0x80, 0x00]);
    assert_eq!(out(&desk), (0.0, 1_000.0));
    assert_eq!(desk.read::<1>(), [0xc2]);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x60, &[0x60, 0x12, 0x30]);
    script.read(0x60, 5);
    script.wait(Span::from_ms(30));
    script.write(0x60, &[0x03, 0x21]);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.read(0x60, 5);
    conforms("mcp4725", "VCC", &[], &script, cut);
    desk().twice(|desk| {
        desk.write(&[0x60, 0x12, 0x30]);
        desk.pass(30);
        desk.read::<5>()
    });
}
