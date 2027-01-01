//! A BME280, as its libraries read it: with the sums of its datasheet, and its
//! own numbers out of its registers.

use protobench_contracts::Span;

use crate::bus::{Desk, conforms};
use crate::wires::Script;

fn desk(held: [f64; 3]) -> Desk {
    let [celsius, hectopascals, humidity] = held;
    let mut desk = Desk::new(
        "bme280",
        "VIN",
        5.0,
        &[
            ("celsius", celsius),
            ("hectopascals", hectopascals),
            ("humidity", humidity),
        ],
    );
    desk.pass(5);
    desk
}

/// The degrees, the hectopascals and the percent, out of the registers alone,
/// in whole numbers as its libraries have them.
#[allow(
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    clippy::precedence,
    clippy::similar_names
)]
pub(crate) fn air(desk: &mut Desk, is_damp: bool) -> [f64; 3] {
    let own: [u8; 24] = desk.from(0x88);
    let word = |n: usize| i64::from(u16::from_le_bytes([own[2 * n], own[2 * n + 1]]));
    let signed = |n: usize| i64::from(i16::from_le_bytes([own[2 * n], own[2 * n + 1]]));
    let data: [u8; 8] = desk.from(0xf7);
    let twenty =
        |n: usize| i64::from(u32::from_be_bytes([0, data[n], data[n + 1], data[n + 2]]) >> 4);

    let read = twenty(3);
    let from = (read >> 3) - (word(0) << 1);
    let more = (read >> 4) - word(0);
    let fine = (from * signed(1) >> 11) + ((more * more >> 12) * signed(2) >> 14);

    let warm = fine - 128_000;
    let less = warm * warm * signed(8) + (warm * signed(7) << 17) + (signed(6) << 35);
    let part = (warm * warm * signed(5) >> 8) + (warm * signed(4) << 12);
    let part = ((1 << 47) + part) * word(3) >> 33;
    let rough = (((1_048_576 - twenty(0)) << 31) - less) * 3125 / part;
    let more = signed(11) * (rough >> 13) * (rough >> 13) >> 25;
    let pressure = ((rough + more + (signed(10) * rough >> 19)) >> 8) + (signed(9) << 4);

    let mut humidity = 0.0;
    if is_damp {
        let [h1]: [u8; 1] = desk.from(0xa1);
        let [a, b, h3, c, d, e, h6]: [u8; 7] = desk.from(0xe1);
        let h2 = i64::from(i16::from_le_bytes([a, b]));
        let h4 = i64::from(c.cast_signed()) << 4 | i64::from(d & 0x0f);
        let h5 = i64::from(e.cast_signed()) << 4 | i64::from(d >> 4);
        let (h1, h3, h6) = (i64::from(h1), i64::from(h3), i64::from(h6.cast_signed()));
        let read = i64::from(u16::from_be_bytes([data[6], data[7]]));
        let warm = fine - 76_800;
        let by_heat = ((warm * h6 >> 10) * ((warm * h3 >> 11) + 32_768) >> 10) + 2_097_152;
        let rough = ((read << 14) - (h4 << 20) - h5 * warm + 16_384) >> 15;
        let rough = rough * ((by_heat * h2 + 8_192) >> 14);
        let sum = rough - (((rough >> 15) * (rough >> 15) >> 7) * h1 >> 4);
        humidity = (sum.clamp(0, 419_430_400) >> 12) as f64 / 1_024.0;
    }
    [
        ((fine * 5 + 128) >> 8) as f64 / 100.0,
        pressure as f64 / 25_600.0,
        humidity,
    ]
}

fn is_near(said: [f64; 3], held: [f64; 3]) {
    for ((said, held), by) in said.into_iter().zip(held).zip([0.011, 0.02, 0.05]) {
        assert!((said - held).abs() < by, "{said} and not {held}");
    }
}

#[test]
fn what_comes_out_of_its_numbers_is_the_air_it_is_in() {
    for held in [
        [25.0, 1_013.25, 50.0],
        [-40.0, 300.0, 0.0],
        [85.0, 1_100.0, 100.0],
        [0.0, 850.0, 99.0],
        [31.7, 954.2, 12.5],
    ] {
        let mut desk = desk(held);
        assert_eq!(desk.from(0xd0), [0x60]);
        // As the library of Adafruit leaves it: everything 16 times, and on.
        desk.write(&[0xf2, 0x05]);
        desk.write(&[0xf4, 0xb7]);
        desk.pass(120);
        is_near(air(&mut desk, true), held);
    }
}

#[test]
fn until_it_is_told_to_measure_it_has_nothing() {
    let mut desk = desk([25.0, 1_000.0, 50.0]);
    let nothing = [0x80, 0, 0, 0x80, 0, 0, 0x80, 0];
    desk.pass(500);
    assert_eq!(desk.from(0xf7), nothing);
    // Once, and then it rests again.
    desk.write(&[0xf2, 0x01, 0xf4, 0x25]);
    assert_eq!(desk.from(0xf3), [0x08]);
    assert_eq!(desk.from(0xf7), nothing);
    desk.pass(9);
    assert_eq!(desk.from(0xf3), [0]);
    assert_eq!(desk.from(0xf4), [0x24]);
    is_near(air(&mut desk, true), [25.0, 1_000.0, 50.0]);
    desk.hand("celsius", 35.0);
    desk.pass(500);
    is_near(air(&mut desk, true), [25.0, 1_000.0, 50.0]);
    // What it is told of the humidity counts once the other is told.
    desk.write(&[0xf2, 0x00]);
    desk.write(&[0xf4, 0x25]);
    desk.pass(9);
    assert_eq!(desk.from::<8>(0xf7)[6..], [0x80, 0]);
    // It begins again, and so does one whose power went.
    desk.write(&[0xe0, 0xb6]);
    desk.pass(3);
    assert_eq!(desk.from(0xf7), nothing);
    assert_eq!(desk.from(0xf4), [0]);
}

/// A filter of 16 takes a sixteenth of what is new each time.
#[test]
fn with_its_filter_it_follows_slowly() {
    let mut desk = desk([20.0, 1_000.0, 50.0]);
    desk.write(&[0xf5, 0x10]);
    desk.write(&[0xf4, 0x27]);
    desk.pass(20);
    is_near(air(&mut desk, false), [20.0, 1_000.0, 0.0]);
    desk.hand("celsius", 30.0);
    desk.pass(30);
    let [partly, ..] = air(&mut desk, false);
    assert!((21.0..28.0).contains(&partly), "{partly}");
    desk.pass(2_000);
    is_near(air(&mut desk, false), [30.0, 1_000.0, 0.0]);
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(3));
    script.write(0x76, &[0xf2, 0x01]);
    script.write(0x76, &[0xf4, 0x27]);
    script.wait(Span::from_ms(30));
    script.write(0x76, &[0xf7]);
    script.read(0x76, 8);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.write(0x76, &[0xf7]);
    script.read(0x76, 8);
    let held = [
        ("celsius", 21.5),
        ("hectopascals", 990.0),
        ("humidity", 60.0),
    ];
    conforms("bme280", "VIN", &held, &script, cut);
    desk([21.5, 990.0, 60.0]).twice(|desk| {
        desk.write(&[0xf4, 0x25]);
        desk.pass(20);
        desk.from::<8>(0xf7)
    });
}
