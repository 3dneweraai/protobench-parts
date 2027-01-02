//! A BMP280, as its libraries read it: what it shares with a BME280 is tested
//! there.

use protobench_contracts::Span;

use crate::bme280::air;
use crate::bus::{Desk, conforms};
use crate::wires::Script;

fn desk(celsius: f64, hectopascals: f64) -> Desk {
    let held = [("celsius", celsius), ("hectopascals", hectopascals)];
    let mut desk = Desk::new("bmp280", "VCC", 3.3, &held);
    desk.put("CSB", 3.3);
    desk.pass(5);
    desk
}

#[test]
fn what_comes_out_of_its_numbers_is_the_air_it_is_in() {
    for (celsius, hectopascals) in [(25.0, 1_013.25), (-40.0, 300.0), (85.0, 1_100.0)] {
        let mut desk = desk(celsius, hectopascals);
        assert_eq!(desk.from(0xd0), [0x58]);
        desk.write(&[0xf4, 0xb7]);
        desk.pass(120);
        let [warm, presses, _] = air(&mut desk, false);
        assert!((warm - celsius).abs() < 0.011, "{warm}");
        assert!((presses - hectopascals).abs() < 0.02, "{presses}");
        // It has nothing of a humidity, nor where to be told of it.
        desk.write(&[0xf2, 0x05]);
        assert_eq!(desk.from(0xf2), [0]);
    }
}

#[test]
fn with_its_csb_low_it_is_gone_until_its_power_comes_again() {
    let mut desk = desk(25.0, 1_000.0);
    assert!(desk.is_there(false));
    desk.put("CSB", 0.0);
    assert!(!desk.is_there(false));
    desk.put("CSB", 3.3);
    desk.pass(5);
    assert!(!desk.is_there(false));
    desk.put("VCC", 0.0);
    desk.pass(5);
    desk.put("VCC", 3.3);
    desk.pass(5);
    assert!(desk.is_there(false));
}

#[test]
fn it_is_an_engine_like_any_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(3));
    script.write(0x76, &[0xf4, 0x27]);
    script.wait(Span::from_ms(30));
    script.write(0x76, &[0xf7]);
    script.read(0x76, 6);
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.read(0x76, 6);
    let held = [("celsius", 21.5), ("hectopascals", 990.0)];
    conforms("bmp280", "VCC", &held, &script, cut);
    desk(21.5, 990.0).twice(|desk| {
        desk.write(&[0xf4, 0x25]);
        desk.pass(20);
        desk.from::<6>(0xf7)
    });
}
