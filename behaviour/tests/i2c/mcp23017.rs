//! An MCP23017, as its libraries set its two ports, read them, and are told.

use protobench_contracts::{Drive, Span};

use crate::bus::{Desk, conforms, leg};
use crate::wires::Script;

fn desk() -> Desk {
    let mut desk = Desk::new("mcp23017", "VDD", 5.0, &[]);
    desk.put("RESET", 5.0);
    desk.pass(1);
    desk
}

fn out(desk: &Desk, name: &str) -> Option<(f64, f64)> {
    match desk.part.drives(leg("mcp23017", name)) {
        Drive::Source {
            voltage,
            resistance,
        } => Some((voltage.0, resistance.0)),
        Drive::HighZ => None,
    }
}

const HIGH: Option<(f64, f64)> = Some((5.0, 40.0));
const LOW: Option<(f64, f64)> = Some((0.0, 40.0));

#[test]
fn a_pin_gives_reads_or_is_pulled_up() {
    let mut desk = desk();
    assert_eq!(desk.from(0), [0xff, 0xff, 0, 0]);
    assert_eq!(out(&desk, "GPA0"), None);
    // The first of each port gives, and the second of B is pulled up.
    desk.write(&[0, 0xfe, 0xfe]);
    desk.write(&[0x0d, 0x02]);
    desk.write(&[0x12, 0x01, 0x00]);
    assert_eq!(out(&desk, "GPA0"), HIGH);
    assert_eq!(out(&desk, "GPB0"), LOW);
    assert_eq!(out(&desk, "GPB1"), Some((5.0, 100_000.0)));
    // What was told is read at one place, and how the pins are at another.
    desk.put("GPA0", 5.0);
    desk.put("GPA7", 5.0);
    desk.put("GPB1", 5.0);
    assert_eq!(desk.from(0x14), [0x01, 0x00]);
    assert_eq!(desk.from(0x12), [0x81, 0x02]);
    // Turned around.
    desk.write(&[2, 0xff]);
    assert_eq!(desk.from(0x12), [0x7e]);
}

#[test]
fn the_registers_of_a_port_can_be_together() {
    let mut desk = desk();
    desk.write(&[0x0a, 0x80]);
    desk.write(&[0x10, 0x0f]);
    assert_eq!(desk.from(0x10), [0x0f]);
    assert_eq!(out(&desk, "GPB7"), LOW);
    desk.write(&[0x05, 0x20]);
    // Told to stay with one register, it goes from a port to the other and back.
    desk.write(&[0x12, 0x00, 0x80, 0x01]);
    assert_eq!(out(&desk, "GPB7"), HIGH);
    assert_eq!(desk.from(0x14), [0x01, 0x80, 0x01]);
    assert_eq!(desk.from(0x0a), [0x20, 0x20]);
}

#[test]
fn it_tells_of_a_change_until_somebody_reads() {
    let mut desk = desk();
    // Pulled low to tell; both legs for both ports.
    desk.write(&[0x0a, 0x44]);
    desk.write(&[0x04, 0x00, 0x01]);
    assert_eq!(out(&desk, "INTA"), None);
    desk.put("GPB0", 5.0);
    desk.pass(1);
    assert_eq!(out(&desk, "INTA"), LOW);
    assert_eq!(out(&desk, "INTB"), LOW);
    desk.put("GPB0", 0.0);
    desk.pass(1);
    assert_eq!(out(&desk, "INTA"), LOW);
    // Who told, and how it was then.
    assert_eq!(desk.from(0x0e), [0x00, 0x01, 0x00, 0x01]);
    assert_eq!(out(&desk, "INTA"), None);
    // Not as it usually is: it tells for as long as it is so.
    desk.write(&[0x06, 0x00, 0x01, 0x00, 0x01]);
    assert_eq!(out(&desk, "INTB"), LOW);
    desk.from::<1>(0x13);
    assert_eq!(out(&desk, "INTB"), LOW);
    desk.put("GPB0", 5.0);
    desk.from::<1>(0x13);
    assert_eq!(out(&desk, "INTB"), None);
}

#[test]
fn held_still_it_begins_again() {
    let mut desk = desk();
    desk.write(&[0, 0x00]);
    desk.write(&[0x14, 0xff]);
    assert_eq!(out(&desk, "GPA3"), HIGH);
    desk.put("RESET", 0.0);
    desk.pass(1);
    assert_eq!(out(&desk, "GPA3"), None);
    desk.put("RESET", 5.0);
    desk.pass(1);
    assert_eq!(desk.from(0), [0xff]);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x20, &[0, 0, 0xf0]);
    script.write(0x20, &[0x14, 0x5a, 0x05]);
    script.write(0x20, &[0x12]);
    script.read(0x20, 2);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.read(0x20, 2);
    conforms("mcp23017", "VDD", &[], &script, cut);
    desk().twice(|desk| {
        desk.write(&[0, 0, 0xf0]);
        desk.write(&[0x14, 0x5a, 0x05]);
        desk.from::<2>(0x14)
    });
}
