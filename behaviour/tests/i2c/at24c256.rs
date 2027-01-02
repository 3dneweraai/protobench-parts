//! An AT24C256, as its libraries use it.

use protobench_contracts::Span;

use crate::bus::{Desk, conforms};
use crate::wires::Script;

fn desk() -> Desk {
    let mut desk = Desk::new("at24c256", "VCC", 5.0, &[]);
    desk.pass(1);
    desk
}

/// Reads from a place on.
fn look<const N: usize>(desk: &mut Desk, place: u16) -> [u8; N] {
    desk.write(&place.to_be_bytes());
    desk.read()
}

/// Writes to a place on, and waits for it.
fn keep(desk: &mut Desk, place: u16, bytes: &[u8]) {
    desk.write(&[&place.to_be_bytes(), bytes].concat());
    desk.pass(6);
}

#[test]
fn what_it_is_given_stays_with_no_power() {
    let mut desk = desk();
    assert_eq!(look(&mut desk, 0x7ffe), [0xff; 4]);
    keep(&mut desk, 0x7ffe, &[1, 2]);
    keep(&mut desk, 0, &[3, 4]);
    desk.put("VCC", 0.0);
    desk.pass(20);
    desk.put("VCC", 5.0);
    desk.pass(1);
    // Past its last place comes its first.
    assert_eq!(look(&mut desk, 0x7ffe), [1, 2, 3, 4]);
    // And with no word of which, the one after the last that was read.
    assert_eq!(desk.read(), [0xff]);
    // It has 15 bits of place, and no more.
    assert_eq!(look(&mut desk, 0x8001), [4]);
}

#[test]
fn past_the_end_of_a_page_it_goes_on_at_its_beginning() {
    let mut desk = desk();
    keep(&mut desk, 62, &[10, 11, 12, 13]);
    assert_eq!(look(&mut desk, 62), [10, 11, 0xff, 0xff]);
    assert_eq!(look(&mut desk, 0), [12, 13, 0xff]);
    // More than a page writes over itself.
    let long: Vec<u8> = (0..70).collect();
    keep(&mut desk, 64, &long);
    assert_eq!(look(&mut desk, 64), [64, 65, 66, 67, 68, 69, 6, 7]);
}

#[test]
fn it_answers_nobody_while_it_writes() {
    let mut desk = desk();
    desk.write(&[0, 5, 99]);
    assert!(!desk.is_there(false) && !desk.is_there(true));
    desk.pass(4);
    assert!(!desk.is_there(false));
    desk.pass(1);
    assert!(desk.is_there(false));
    assert_eq!(look(&mut desk, 5), [99]);
    // Only to say a place takes it no time.
    desk.write(&[0, 5]);
    assert!(desk.is_there(false));
}

#[test]
fn held_high_its_wp_keeps_what_is_there() {
    let mut desk = desk();
    keep(&mut desk, 9, &[1]);
    desk.put("WP", 5.0);
    desk.write(&[0, 9, 2]);
    assert!(desk.is_there(false));
    assert_eq!(look(&mut desk, 9), [1]);
    desk.put("WP", 0.0);
    keep(&mut desk, 9, &[2]);
    assert_eq!(look(&mut desk, 9), [2]);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x50, &[0, 0, 1, 2, 3]);
    script.wait(Span::from_ms(2));
    script.write(0x50, &[0, 0]);
    script.wait(Span::from_ms(4));
    script.write(0x50, &[0, 0]);
    script.read(0x50, 4);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.read(0x50, 2);
    conforms("at24c256", "VCC", &[], &script, cut);
    desk().twice(|desk| {
        keep(desk, 300, &[7, 8]);
        look::<3>(desk, 300)
    });
}
