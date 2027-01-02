//! A PCA9685, as its libraries set it, by what its outputs do.

use protobench_contracts::{Drive, PinId, Span, Time};

use crate::bus::{Desk, conforms, leg};
use crate::wires::Script;

fn desk() -> Desk {
    let mut desk = Desk::new("pca9685", "VCC", 5.0, &[]);
    desk.pass(1);
    desk
}

/// As the library of Adafruit begins, at 50 rounds a second.
fn at_fifty() -> Desk {
    let mut desk = desk();
    desk.write(&[0xfe, 121]);
    desk.write(&[0, 0x20]);
    desk.pass(1);
    desk
}

/// A step of a round at that speed.
fn steps(many: u64) -> Span {
    Span::from_ps(many * 40_000 * 122)
}

fn is_up(drive: Drive) -> bool {
    matches!(drive, Drive::Source { voltage, .. } if voltage.0 > 2.5)
}

/// When an output went up, and when down.
fn moves(desk: &Desk, pin: PinId) -> [Vec<Time>; 2] {
    [true, false].map(|up| {
        let those = desk.did.iter().filter(|(_, one, _)| *one == pin);
        let those = those.filter(|(.., drive)| is_up(*drive) == up);
        those.map(|(at, ..)| *at).collect()
    })
}

fn pulse(output: u8, up: u16, down: u16) -> [u8; 5] {
    let ([a, b], [c, d]) = (up.to_le_bytes(), down.to_le_bytes());
    [6 + 4 * output, a, b, c, d]
}

#[test]
fn a_pulse_is_as_wide_as_told_and_goes_on_alone() {
    let mut desk = at_fifty();
    desk.write(&pulse(0, 0, 307));
    desk.write(&pulse(15, 1_000, 1_205));
    desk.pass(25);
    desk.did.clear();
    desk.pass(100);
    for (output, wide) in [("0", 307), ("15", 205)] {
        let [up, down] = moves(&desk, leg("pca9685", output));
        assert!(up.len() >= 4, "{output} went up {} times", up.len());
        for pair in up.windows(2) {
            assert_eq!(pair[1] - pair[0], steps(4_096));
        }
        let end = down.iter().find(|at| **at > up[0]).unwrap();
        assert_eq!(*end - up[0], steps(wide));
    }
    let [first, last] = ["0", "15"].map(|output| moves(&desk, leg("pca9685", output))[0].clone());
    let apart = last.iter().find(|at| **at > first[0]).unwrap();
    assert_eq!(*apart - first[0], steps(1_000));
}

#[test]
fn one_may_be_always_up_or_go_across_the_end() {
    let mut desk = at_fifty();
    desk.write(&pulse(1, 0x1000, 0));
    desk.write(&pulse(2, 4_000, 100));
    desk.pass(25);
    assert!(is_up(desk.part.drives(leg("pca9685", "1"))));
    desk.did.clear();
    desk.pass(60);
    let [up, down] = moves(&desk, leg("pca9685", "2"));
    let end = down.iter().find(|at| **at > up[0]).unwrap();
    assert_eq!(*end - up[0], steps(196));
    assert!(moves(&desk, leg("pca9685", "1")).iter().all(Vec::is_empty));
    // Down for good wins over up for good.
    desk.write(&pulse(1, 0x1000, 0x1000));
    assert!(!is_up(desk.part.drives(leg("pca9685", "1"))));
}

#[test]
fn its_registers_are_read_back() {
    let mut desk = desk();
    assert_eq!(desk.from(0), [0x11]);
    assert_eq!(desk.from(1), [0x04]);
    assert_eq!(desk.from(0xfe), [30]);
    assert_eq!(desk.from(9), [0x10]);
    // Its clock is set only while it rests, and never below 3.
    desk.write(&[0xfe, 1]);
    assert_eq!(desk.from(0xfe), [3]);
    desk.write(&[0, 0x20]);
    desk.write(&[0xfe, 121]);
    assert_eq!(desk.from(0xfe), [3]);
    // All at once.
    desk.write(&[0xfa, 1, 2, 3, 4]);
    assert_eq!(desk.from(6), [1, 2, 3, 4, 1, 2, 3, 4]);
    // At rest in the middle of a pulse, it says that it has where to go on.
    desk.write(&[0, 0x30]);
    assert_eq!(desk.from(0), [0xb0]);
    // Which is cleared by writing it, and not by leaving it out.
    desk.write(&[0, 0x30]);
    assert_eq!(desk.from(0), [0xb0]);
    desk.write(&[0, 0xa0]);
    assert_eq!(desk.from(0), [0x20]);
}

#[test]
fn a_leg_turns_them_all_off() {
    let mut desk = at_fifty();
    desk.write(&pulse(3, 0x1000, 0));
    assert!(is_up(desk.part.drives(leg("pca9685", "3"))));
    desk.put("OE", 5.0);
    desk.pass(1);
    assert!(!is_up(desk.part.drives(leg("pca9685", "3"))));
    desk.put("OE", 0.0);
    desk.pass(1);
    assert!(is_up(desk.part.drives(leg("pca9685", "3"))));
    // Turned around, and pulled low only.
    desk.write(&[1, 0x14]);
    assert!(!is_up(desk.part.drives(leg("pca9685", "3"))));
    desk.write(&[1, 0x00]);
    assert_eq!(desk.part.drives(leg("pca9685", "3")), Drive::HighZ);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(2));
    script.write(0x40, &[0xfe, 5]);
    script.write(0x40, &[0, 0x20]);
    script.write(0x40, &pulse(0, 100, 900));
    script.write(0x40, &pulse(7, 3_000, 200));
    script.wait(Span::from_ms(4));
    let cut = script.at;
    script.wait(Span::from_ms(20));
    script.write(0x40, &[0]);
    script.read(0x40, 2);
    conforms("pca9685", "VCC", &[], &script, cut);
    let mut desk = at_fifty();
    desk.write(&pulse(0, 0, 307));
    desk.twice(|desk| {
        desk.did.clear();
        desk.pass(50);
        desk.did.len()
    });
}
