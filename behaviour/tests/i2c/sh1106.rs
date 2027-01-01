//! An SH1106, as a library draws on it and as one for an SSD1306 does.

use protobench_contracts::Span;
use protobench_parts::Panel;

use crate::bus::{Desk, conforms};
use crate::wires::Script;

/// What turns it on, the right way up.
const BEGIN: [u8; 5] = [0x00, 0xa1, 0xc8, 0x40, 0xaf];

fn panel(desk: &Desk) -> Panel {
    desk.part.works().panel().unwrap().clone()
}

/// Every byte of its memory, a page at a time as its libraries do.
fn fill(desk: &mut Desk, byte: u8) {
    for page in 0..8 {
        desk.write(&[0x00, 0xb0 | page, 0x00, 0x10]);
        let mut dots = [byte; 133];
        dots[0] = 0x40;
        desk.write(&dots);
    }
}

/// One that is on, with nothing on it.
fn desk() -> Desk {
    let mut desk = Desk::new("sh1106", "VCC", 5.0, &[]);
    desk.pass(2);
    desk.write(&BEGIN);
    fill(&mut desk, 0);
    desk
}

#[test]
fn its_memory_comes_with_noise_and_its_glass_off() {
    let mut desk = Desk::new("sh1106", "VCC", 5.0, &[]);
    desk.pass(2);
    assert_eq!(desk.read(), [0x48]);
    assert!(!panel(&desk).is_on());
    desk.write(&BEGIN);
    let lit = panel(&desk).count();
    assert!((3_500..4_700).contains(&lit), "{lit}");
    assert_eq!(desk.read(), [0x08]);
    fill(&mut desk, 0);
    assert_eq!(panel(&desk).count(), 0);
}

#[test]
fn the_glass_is_on_the_columns_in_the_middle() {
    let mut desk = desk();
    let panel = panel(&desk);
    // The first two are on no glass, and the next is its left edge.
    desk.write(&[0x00, 0xb0, 0x00, 0x10]);
    desk.write(&[0x40, 0xff, 0xff, 0x01]);
    assert_eq!(panel.bounds(), Some([0, 0, 0, 0]));
    // Column 129 is the right one, and the last page ends at the bottom.
    desk.write(&[0x00, 0xb7, 0x01, 0x18]);
    desk.write(&[0x40, 0x80, 0xff, 0xff, 0xff, 0xff]);
    assert_eq!(panel.count(), 2);
    assert!(panel.dot(127, 63));
    // Turned around, the memory stays where it is and the glass is the other
    // way up: and with every dot the other way.
    desk.write(&[0x00, 0xa0, 0xc0]);
    assert!(panel.dot(127, 63) && panel.dot(0, 0) && panel.count() == 2);
    desk.write(&[0x00, 0xa7]);
    assert_eq!(panel.count(), 8_190);
    desk.write(&[0x00, 0xa6, 0xa5]);
    assert_eq!(panel.count(), 8_192);
}

#[test]
fn what_is_drawn_for_the_other_chip_comes_out_broken() {
    let mut desk = desk();
    // All of it at once, from the first column, as for an SSD1306.
    desk.write(&[
        0x00, 0xb0, 0x10, 0x20, 0x00, 0x21, 0x00, 0x7f, 0x22, 0x00, 0x07,
    ]);
    let mut dots = [0xff; 1_025];
    dots[0] = 0x40;
    desk.write(&dots);
    // It goes along one page from the column that the last of these says, and
    // the picture begins at the row that another does.
    let panel = panel(&desk);
    assert_eq!(panel.count(), 8 * 123);
    assert_eq!(panel.bounds(), Some([5, 1, 127, 8]));
}

#[test]
fn what_it_keeps_is_read_back() {
    let mut desk = desk();
    desk.write(&[0x00, 0xb2, 0x05, 0x10]);
    desk.write(&[0x40, 0x11, 0x22, 0x33]);
    desk.write(&[0x00, 0x05, 0x10]);
    desk.write(&[0x40]);
    assert_eq!(desk.read(), [0x00, 0x11, 0x22, 0x33]);
    // To change one, it stays at it after it is read.
    desk.write(&[0x00, 0x06, 0x10, 0xe0]);
    desk.write(&[0x40]);
    assert_eq!(desk.read(), [0x00, 0x22]);
    desk.write(&[0x40, 0x2a]);
    desk.write(&[0x00, 0xee]);
    desk.write(&[0x40]);
    assert_eq!(desk.read(), [0x00, 0x2a, 0x33]);
}

#[test]
fn a_glass_it_does_not_have_stops_the_run() {
    for (bytes, told) in [
        ([0x00, 0xa8, 0x1f], "32 rows"),
        ([0x00, 0xd3, 0x08], "shifted by 8"),
        ([0x00, 0xda, 0x02], "0xDA 0x12"),
        ([0x12, 0x00, 0x00], "what follows"),
    ] {
        let mut desk = desk();
        let wrong = desk.tries(&bytes).unwrap_err().to_string();
        assert!(wrong.contains(told), "{wrong}");
    }
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x3c, &BEGIN);
    script.write(0x3c, &[0x40, 1, 2, 3, 4]);
    script.read(0x3c, 2);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.write(0x3c, &BEGIN);
    script.write(0x3c, &[0x40, 1, 2, 3, 4]);
    script.wait(Span::from_ms(1));
    conforms("sh1106", "VCC", &[], &script, cut);
}
