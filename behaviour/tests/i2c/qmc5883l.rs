//! A QMC5883L, as its libraries read it.

use protobench_contracts::{Drive, Span};

use crate::bus::{Desk, conforms, leg};
use crate::wires::Script;

const HELD: [(&str, f64); 3] = [("heading", 90.0), ("microteslas", 25.0), ("upward", -40.0)];

/// One that measures 200 times a second, up to so many gauss.
fn desk(control: u8) -> Desk {
    let mut desk = Desk::new("qmc5883l", "VCC", 5.0, &HELD);
    desk.pass(1);
    desk.write(&[0x0b, 0x01]);
    desk.write(&[0x09, control]);
    desk.pass(6);
    desk
}

fn axes(desk: &mut Desk) -> [i16; 3] {
    let said: [u8; 6] = desk.from(0);
    [0, 2, 4].map(|at| i16::from_le_bytes([said[at], said[at + 1]]))
}

fn rings(desk: &Desk) -> bool {
    let ready = desk.part.drives(leg("qmc5883l", "DRDY"));
    matches!(ready, Drive::Source { voltage, .. } if voltage.0 > 3.0)
}

#[test]
fn what_it_says_is_the_field_by_the_way_it_points() {
    // Up to 2 gauss, and up to 8.
    for (control, steps) in [(0x0d, 12_000.0), (0x1d, 3_000.0)] {
        let mut desk = desk(control);
        for (heading, [x, y]) in [
            (0.0, [0.25, 0.0]),
            (90.0, [0.0, 0.25]),
            (180.0, [-0.25, 0.0]),
        ] {
            desk.hand("heading", heading);
            desk.pass(6);
            let said = axes(&mut desk).map(|count| f64::from(count) / steps);
            for (said, is) in said.into_iter().zip([x, y, -0.4]) {
                assert!((said - is).abs() < 1.0 / steps, "{said} and not {is}");
            }
        }
    }
}

#[test]
fn it_says_that_there_is_something_to_read() {
    let mut desk = desk(0x0d);
    assert!(rings(&desk));
    assert_eq!(desk.from(6), [1]);
    desk.pass(6);
    // One went by with nobody to read it.
    assert_eq!(desk.from(6), [5]);
    axes(&mut desk);
    assert!(!rings(&desk));
    assert_eq!(desk.from(6), [0]);
    // A magnet beside it is too much.
    desk.hand("microteslas", 1_000.0);
    desk.pass(6);
    assert_eq!(desk.from(6), [3]);
    // At rest it says no more, and that the last was too much stays said.
    desk.write(&[9, 0]);
    axes(&mut desk);
    desk.pass(20);
    assert_eq!(desk.from(6), [2]);
    // Begun again, it is as it was.
    desk.write(&[0x0a, 0x80]);
    assert_eq!(desk.from(9), [0, 0, 0, 0, 0xff]);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x0d, &[0x09, 0x0d]);
    script.wait(Span::from_ms(12));
    script.write(0x0d, &[0]);
    script.read(0x0d, 6);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.read(0x0d, 2);
    conforms("qmc5883l", "VCC", &HELD, &script, cut);
    desk(0x0d).twice(|desk| {
        desk.pass(6);
        axes(desk)
    });
}
