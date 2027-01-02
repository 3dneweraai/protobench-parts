//! A glass of 128 by 32 dots: the chip of the larger one, with half its rows.

use protobench_contracts::Span;
use protobench_parts::Panel;

use crate::bus::{Desk, conforms};
use crate::wires::Script;

/// What the libraries send for a glass of this size, the right way up.
const BEGIN: [u8; 14] = [
    0x00, 0xa8, 0x1f, 0xd3, 0x00, 0x40, 0x8d, 0x14, 0x20, 0x00, 0xa1, 0xc8, 0xda, 0x02,
];

/// One that is on, with nothing in its memory.
fn desk() -> (Desk, Panel) {
    let mut desk = Desk::new("oled_128x32", "VCC", 5.0, &[]);
    desk.pass(2);
    desk.write(&BEGIN);
    let mut nothing = [0; 1_025];
    nothing[0] = 0x40;
    desk.write(&nothing);
    desk.write(&[0x00, 0xaf]);
    let panel = desk.part.works().panel().unwrap().clone();
    (desk, panel)
}

#[test]
fn it_shows_the_first_half_of_its_memory() {
    let (mut desk, panel) = desk();
    assert_eq!((panel.size(), panel.count()), ([128, 32], 0));
    assert!(panel.is_on());
    // A column of each page: those of the last four are on no glass.
    for page in 0..8 {
        desk.write(&[0x00, 0x22, page, 7, 0x21, page, 127]);
        desk.write(&[0x40, 0xff]);
    }
    assert_eq!(panel.count(), 32);
    assert_eq!(panel.bounds(), Some([0, 0, 3, 31]));
    // From another row on, they are.
    desk.write(&[0x00, 0x60]);
    assert_eq!(panel.bounds(), Some([4, 0, 7, 31]));
    // The other way up, the top is at the bottom.
    desk.write(&[0x00, 0x40, 0xc0]);
    assert!(panel.dot(0, 31) && panel.dot(3, 0) && !panel.dot(0, 0));
    desk.write(&[0x00, 0xa5]);
    assert_eq!(panel.count(), 128 * 32);
}

#[test]
fn told_that_it_is_the_larger_one_it_stops_the_run() {
    for (bytes, told) in [
        ([0x00, 0xa8, 0x3f], "has 32, and wants 0xA8 0x1F"),
        ([0x00, 0xda, 0x12], "128 by 32, they are as 0xDA 0x02"),
    ] {
        let (mut desk, _) = desk();
        let wrong = desk.tries(&bytes).unwrap_err().to_string();
        assert!(wrong.contains(told), "{wrong}");
    }
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x3c, &BEGIN);
    script.write(0x3c, &[0x00, 0xaf]);
    script.write(0x3c, &[0x40, 1, 2, 3, 4]);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.write(0x3c, &BEGIN);
    script.write(0x3c, &[0x00, 0xaf]);
    script.write(0x3c, &[0x40, 1, 2, 3, 4]);
    script.wait(Span::from_ms(1));
    conforms("oled_128x32", "VCC", &[], &script, cut);
}
