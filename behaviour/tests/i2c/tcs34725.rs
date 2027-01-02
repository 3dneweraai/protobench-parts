//! A TCS34725, as its libraries read it.

use protobench_contracts::{Drive, Span};

use crate::bus::{Desk, conforms, leg};
use crate::wires::Script;

const HELD: [(&str, f64); 4] = [
    ("red", 255.0),
    ("green", 128.0),
    ("blue", 0.0),
    ("lux", 0.0),
];

/// One that counts for 50.4 ms, 4 times over, as most sketches have it.
fn desk() -> Desk {
    let mut desk = Desk::new("tcs34725", "VIN", 5.0, &HELD);
    desk.put("LED", 5.0);
    desk.write(&[0x81, 0xeb]);
    desk.write(&[0x8f, 0x01]);
    desk.write(&[0x80, 0x01]);
    desk.pass(3);
    desk.write(&[0x80, 0x03]);
    desk.pass(54);
    desk
}

/// Whether it says that there is a measure. What it has to tell of is in the
/// same byte.
fn is_ready(desk: &mut Desk) -> bool {
    desk.from::<1>(0x93)[0] & 1 == 1
}

/// All of the light, and its red, green and blue.
fn counts(desk: &mut Desk) -> [u16; 4] {
    let said: [u8; 8] = desk.from(0xb4);
    [0, 2, 4, 6].map(|at| u16::from_le_bytes([said[at], said[at + 1]]))
}

#[test]
fn what_it_counts_is_the_color_of_what_is_in_front() {
    let mut desk = desk();
    assert_eq!(desk.from(0x92), [0x44]);
    assert!(is_ready(&mut desk));
    let [all, red, green, blue] = counts(&mut desk);
    assert_eq!([red, green, blue], [3_226, 1_619, 0]);
    assert_eq!(all, red + green + blue);
    // Asked for two bytes with no word of going on, as the library of Adafruit
    // does, it gives the two of that count.
    assert_eq!(u16::from_le_bytes(desk.from(0x96)), red);
    // With its LED out, in the dark, there is nothing.
    desk.put("LED", 0.0);
    desk.pass(60);
    assert_eq!(counts(&mut desk), [0; 4]);
}

/// The sums of its maker's note, as its libraries have them.
#[test]
fn the_light_of_a_room_is_as_many_lux() {
    let mut desk = desk();
    desk.put("LED", 0.0);
    for name in ["red", "green", "blue"] {
        desk.hand(name, 255.0);
    }
    for room in [300.0, 5_000.0] {
        desk.hand("lux", room);
        desk.pass(110);
        let [_, red, green, blue] = counts(&mut desk).map(f64::from);
        let lux = (0.136 * red + green - 0.444 * blue) * 310.0 / (50.4 * 4.0);
        assert!((lux / room - 1.0).abs() < 0.02, "{lux} and not {room}");
    }
}

#[test]
fn it_fills_up_and_forgets_as_it_is_told() {
    let mut desk = desk();
    // 60 times over there is more than it counts to: 1,024 in each step.
    desk.write(&[0x8f, 0x03]);
    desk.write(&[0x81, 0xfc]);
    desk.pass(80);
    assert_eq!(counts(&mut desk), [4_096, 4_096, 4_096, 0]);
    // One register alone, again and again.
    assert_eq!(desk.from(0x92), [0x44, 0x44, 0x44]);
    desk.write(&[0x80, 0x00]);
    desk.write(&[0x80, 0x03]);
    assert!(!is_ready(&mut desk));
}

#[test]
fn its_leg_tells_out_of_its_limits() {
    let mut desk = desk();
    let rings = |desk: &Desk| desk.part.drives(leg("tcs34725", "INT")) != Drive::HighZ;
    // Above 6,000 of all the light, twice in a row.
    desk.write(&[0xa4, 0, 0, 0x70, 0x17]);
    desk.write(&[0x8c, 0x02]);
    desk.write(&[0xe6]);
    desk.write(&[0x80, 0x13]);
    desk.pass(160);
    assert!(!rings(&desk));
    desk.hand("blue", 255.0);
    desk.pass(54);
    assert!(!rings(&desk));
    desk.pass(60);
    assert!(rings(&desk));
    assert_eq!(desk.from(0x93), [0x11]);
    desk.hand("blue", 0.0);
    desk.pass(60);
    assert!(rings(&desk));
    desk.write(&[0xe6]);
    assert!(!rings(&desk));
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x29, &[0x81, 0xfc]);
    script.write(0x29, &[0x80, 0x13]);
    script.wait(Span::from_ms(15));
    script.write(0x29, &[0xb4]);
    script.read(0x29, 8);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.read(0x29, 2);
    conforms("tcs34725", "VIN", &HELD, &script, cut);
    desk().twice(|desk| {
        desk.pass(60);
        counts(desk)
    });
}
