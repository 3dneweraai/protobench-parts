//! An HMC5883L, as its libraries read it.

use protobench_contracts::{Drive, Span, Time};

use crate::bus::{Desk, conforms, leg};
use crate::wires::Script;

const HELD: [(&str, f64); 3] = [("heading", 90.0), ("microteslas", 25.0), ("upward", -40.0)];

fn desk() -> Desk {
    let mut desk = Desk::new("hmc5883l", "VCC", 5.0, &HELD);
    desk.pass(10);
    desk
}

/// X, Z and Y, as it gives them.
fn axes(desk: &mut Desk) -> [i16; 3] {
    let said: [u8; 6] = desk.from(3);
    [0, 2, 4].map(|at| i16::from_be_bytes([said[at], said[at + 1]]))
}

#[test]
fn it_says_who_it_is_and_measures_once_as_it_wakes() {
    let mut desk = desk();
    assert_eq!(&desk.from::<3>(10), b"H43");
    assert_eq!(desk.from(0), [0x10, 0x20, 0x01]);
    assert_eq!(axes(&mut desk), [0, -436, 273]);
    // Once is once.
    desk.hand("heading", 0.0);
    desk.pass(100);
    assert_eq!(axes(&mut desk), [0, -436, 273]);
    desk.write(&[2, 1]);
    desk.pass(7);
    assert_eq!(axes(&mut desk), [273, -436, 0]);
}

#[test]
fn it_goes_on_by_itself_at_any_gain() {
    let mut desk = desk();
    desk.write(&[0, 0x18, 0x00, 0x00]);
    desk.pass(20);
    assert_eq!(axes(&mut desk), [0, -548, 343]);
    desk.write(&[1, 0xe0]);
    desk.pass(20);
    // The one that was waiting to be read was of the other gain.
    axes(&mut desk);
    desk.pass(20);
    assert_eq!(axes(&mut desk), [0, -92, 58]);
    // What does not fit has a number of its own.
    desk.hand("microteslas", 1_000.0);
    desk.pass(20);
    axes(&mut desk);
    desk.pass(20);
    assert_eq!(axes(&mut desk), [0, -92, -4_096]);
}

fn is_low(drive: Drive) -> bool {
    matches!(drive, Drive::Source { voltage, .. } if voltage.0 < 1.0)
}

#[test]
fn its_leg_tells_of_each() {
    let mut desk = desk();
    desk.write(&[0, 0x18, 0x20, 0x00]);
    desk.did.clear();
    desk.pass(100);
    let ready = leg("hmc5883l", "DRDY");
    let fell = desk
        .did
        .iter()
        .filter(|(_, pin, drive)| *pin == ready && is_low(*drive));
    let fell: Vec<Time> = fell.map(|(at, ..)| *at).collect();
    assert_eq!(fell.len(), 7);
    assert_eq!(fell[1] - fell[0], Span::from_us(13_333));
    let rose = desk.did.iter().find(|(at, ..)| *at > fell[0]).unwrap();
    assert_eq!(rose.0 - fell[0], Span::from_us(250));
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x1e, &[0, 0x18, 0x20, 0x00]);
    script.wait(Span::from_ms(20));
    script.write(0x1e, &[3]);
    script.read(0x1e, 6);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.read(0x1e, 2);
    conforms("hmc5883l", "VCC", &HELD, &script, cut);
    desk().twice(|desk| {
        desk.write(&[2, 0]);
        desk.pass(80);
        axes(desk)
    });
}
