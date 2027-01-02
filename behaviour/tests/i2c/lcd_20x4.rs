//! A display of four lines of twenty, as the usual library writes on it.

use protobench_contracts::Span;
use protobench_parts::Screen;

use crate::bus::{Desk, conforms};
use crate::wires::Script;

const RS: u8 = 0x01;
const E: u8 = 0x04;
const LIGHT: u8 = 0x08;

/// What goes to the adapter for half a byte, with a pulse of E.
fn half(half: u8, select: u8) -> [u8; 2] {
    let port = half << 4 | select | LIGHT;
    [port | E, port]
}

fn whole(desk: &mut Desk, byte: u8, select: u8) {
    desk.write(&half(byte >> 4, select));
    desk.write(&half(byte & 0x0f, select));
}

/// An instruction, and the time it takes.
fn command(desk: &mut Desk, byte: u8) {
    whole(desk, byte, 0);
    desk.pass(if byte < 4 { 2 } else { 1 });
}

fn text(desk: &mut Desk, text: &str) {
    for byte in text.bytes() {
        whole(desk, byte, RS);
    }
}

/// One that is on and clear, of two lines to its chip.
fn desk() -> (Desk, Screen) {
    let mut desk = Desk::new("lcd_20x4", "VCC", 5.0, &[]);
    desk.pass(50);
    for pause in [5, 5, 1] {
        desk.write(&half(0x3, 0));
        desk.pass(pause);
    }
    desk.write(&half(0x2, 0));
    for byte in [0x28, 0x0c, 0x01, 0x06] {
        command(&mut desk, byte);
    }
    let screen = desk.part.works().screen().unwrap().clone();
    (desk, screen)
}

/// Four lines, each as long as the glass.
fn of(lines: [&str; 4]) -> Vec<String> {
    lines.map(|line| format!("{line:<20}")).to_vec()
}

#[test]
fn each_line_begins_where_the_libraries_look_for_it() {
    let (mut desk, screen) = desk();
    assert!(screen.is_lit());
    for (at, name) in [
        (0x00, "one"),
        (0x40, "two"),
        (0x14, "three"),
        (0x54, "four"),
    ] {
        command(&mut desk, 0x80 | at);
        text(&mut desk, name);
    }
    assert_eq!(screen.lines(), of(["one", "two", "three", "four"]));
    // And each ends where the glass does: its last place is the corner.
    command(&mut desk, 0x80 | 0x67);
    text(&mut desk, "\u{7f}");
    assert!(screen.lines()[3].ends_with('←'));
    assert!((95..100).any(|x| (24..32).any(|y| screen.dot(x, y))));
}

#[test]
fn what_runs_past_the_first_line_goes_on_in_the_third() {
    let (mut desk, screen) = desk();
    text(&mut desk, "abcdefghijklmnopqrstuvwxyz");
    let lines = of(["abcdefghijklmnopqrst", "", "uvwxyz", ""]);
    assert_eq!(screen.lines(), lines);
    // The two of them are one line of 40, which goes around when it moves.
    command(&mut desk, 0x18);
    let lines = of(["bcdefghijklmnopqrstu", "", "vwxyz              a", ""]);
    assert_eq!(screen.lines(), lines);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    let begin = |script: &mut Script| {
        script.wait(Span::from_ms(20));
        for byte in [0x2, 0x2, 0x8, 0x0, 0xf] {
            script.write(0x27, &half(byte, 0));
            script.wait(Span::from_us(50));
        }
        script.write(0x27, &half(0x4, RS));
        script.write(0x27, &half(0x1, RS));
    };
    begin(&mut script);
    script.read(0x27, 1);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    begin(&mut script);
    script.wait(Span::from_ms(1));
    conforms("lcd_20x4", "VCC", &[], &script, cut);
}
