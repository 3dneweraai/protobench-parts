//! The colour display on its wires, bit by bit, from a chip of 3.3 V. What its
//! chip does with each byte is tested in `shared/tft`.

use behaviour::{Coded, Tft};
use protobench_contracts::{Engine, EngineError, Input, PinId, Span, Time, Volt};
use protobench_parts::Picture;

const RED: [u8; 3] = [0xff, 0, 0];
const BLUE: [u8; 3] = [0, 0, 0xff];
const WHITE: [u8; 3] = [0xff; 3];

struct Wires {
    tft: Coded,
    at: Time,
}

impl Wires {
    /// One with power, its light on and its reset let go.
    fn fed() -> Self {
        let mut wires = Self::new();
        for (leg, volts) in [(Tft::LED, 3.3), (Tft::VCC, 5.0), (Tft::RESET, 3.3)] {
            wires.set(leg, volts);
        }
        wires.passes(200);
        wires
    }

    fn new() -> Self {
        let mut wires = Self {
            tft: Coded::new("st7735", &[]),
            at: Time::ZERO,
        };
        wires.set(Tft::CS, 3.3);
        wires
    }

    fn set(&mut self, pin: PinId, volts: f64) {
        self.try_set(pin, volts).unwrap();
    }

    fn try_set(&mut self, pin: PinId, volts: f64) -> Result<(), EngineError> {
        let voltage = Some(Volt(volts));
        self.tft.apply(self.at, Input::Pin { pin, voltage })?;
        // It has nothing to say to anyone.
        assert_eq!(self.tft.next_event(), None);
        Ok(())
    }

    fn passes(&mut self, ms: u64) {
        for _ in 0..ms {
            self.tft.resists(5.0);
        }
        self.at = self.at + Span::from_ms(ms);
    }

    fn try_send(&mut self, is_data: bool, byte: u8) -> Result<(), EngineError> {
        let volts = |is_high: bool| if is_high { 3.3 } else { 0.0 };
        self.try_set(Tft::A0, volts(is_data))?;
        self.try_set(Tft::CS, 0.0)?;
        for bit in (0..8).rev() {
            self.try_set(Tft::SDA, volts(byte >> bit & 1 == 1))?;
            self.try_set(Tft::SCK, 3.3)?;
            self.at = self.at + Span::from_ns(62);
            self.try_set(Tft::SCK, 0.0)?;
        }
        self.try_set(Tft::CS, 3.3)
    }

    fn send(&mut self, command: u8, data: &[u8]) {
        self.try_send(false, command).unwrap();
        for byte in data {
            self.try_send(true, *byte).unwrap();
        }
    }

    fn wakes(&mut self) {
        self.send(0x11, &[]);
        self.at = self.at + Span::from_ms(120);
        self.send(0x29, &[]);
    }

    fn picture(&self) -> Picture {
        self.tft.works().picture().unwrap()
    }
}

#[test]
fn it_is_talked_to_by_its_wires() {
    let mut wires = Wires::fed();
    wires.wakes();
    wires.send(0x3a, &[0x05]);
    wires.send(0x2c, &[0xf8, 0x00, 0x00, 0x1f]);
    let picture = wires.picture();
    assert!(picture.is_on() && picture.is_lit());
    assert_eq!((picture.across(), picture.down()), (128, 160));
    assert_eq!([picture.dot(127, 159), picture.dot(126, 159)], [RED, BLUE]);
    // With its power gone and back it is as it came.
    wires.set(Tft::VCC, 0.0);
    assert!(!wires.picture().is_on());
    wires.set(Tft::VCC, 5.0);
    wires.wakes();
    assert!(wires.picture().is_on() && wires.picture().dot(127, 159) != RED);
}

#[test]
fn it_hears_nothing_until_its_reset_is_let_go() {
    let mut wires = Wires::new();
    wires.set(Tft::VCC, 5.0);
    wires.wakes();
    assert!(!wires.picture().is_on());
    wires.set(Tft::RESET, 3.3);
    wires.at = wires.at + Span::from_ms(5);
    wires.wakes();
    assert!(wires.picture().is_on());
}

/// What everybody sees who forgot a wire: nothing with no light, and a white
/// glass with nothing but the light.
#[test]
fn its_light_shines_by_itself_and_all_of_it_while_nothing_woke_it() {
    let mut wires = Wires::new();
    wires.passes(200);
    assert!(!wires.picture().is_lit());
    wires.set(Tft::LED, 3.3);
    wires.passes(200);
    let picture = wires.picture();
    assert!(picture.brightness() > 0.99 && !picture.is_on());
    assert!(picture.dots().all(|dot| dot == WHITE));
}

#[test]
fn what_it_does_not_do_stops_the_bench_and_says_what() {
    for (command, data, said) in [
        (0x12, None, "a part of its glass"),
        (0x37, Some(1), "scroll"),
    ] {
        let mut wires = Wires::fed();
        let went = wires.try_send(false, command);
        let went = match data {
            Some(byte) => went.and_then(|()| wires.try_send(true, byte)),
            None => went,
        };
        let why = went.unwrap_err().to_string();
        assert!(why.contains(said), "{why}");
    }
}

#[test]
fn it_goes_back_to_the_middle_of_a_dot() {
    let mut wires = Wires::fed();
    wires.wakes();
    wires.send(0x3a, &[0x05]);
    wires.send(0x2c, &[0xf8, 0x00, 0x00]);
    let (mut kept, at) = (Vec::new(), wires.at);
    wires.tft.snapshot(&mut kept).unwrap();
    let before = wires.picture();
    wires.try_send(true, 0x1f).unwrap();
    let once = wires.picture();
    assert_eq!(once.dot(126, 159), BLUE);
    wires.send(0x28, &[]);
    wires.tft.rewind(&mut &kept[..]).unwrap();
    wires.at = at;
    assert_eq!(wires.picture(), before);
    wires.try_send(true, 0x1f).unwrap();
    assert_eq!(wires.picture(), once);
}

/// Each moment the bench goes back to keeps what its memory is then. The noise
/// it wakes with is the most there can be: nearly no byte is a zero.
fn weighs_little_more_than(dots: usize, id: &'static str) {
    let mut tft = Coded::new(id, &[]);
    let voltage = Some(Volt(5.0));
    let on = Input::Pin {
        pin: Tft::VCC,
        voltage,
    };
    tft.apply(Time::ZERO, on).unwrap();
    let mut kept = Vec::new();
    tft.snapshot(&mut kept).unwrap();
    println!("{id}: {} bytes", kept.len());
    // Two bytes a dot, and which bytes they are.
    assert!((dots * 2..dots * 2 * 4 / 3).contains(&kept.len()));
}

#[test]
fn a_moment_to_go_back_to_weighs_little_more_than_its_dots() {
    weighs_little_more_than(128 * 160, "st7735");
    weighs_little_more_than(240 * 320, "ili9341");
}
