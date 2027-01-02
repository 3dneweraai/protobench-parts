//! The strip of lights, pulse by pulse.

use behaviour::{Coded, Pixels, Strip, eight_lights};
use protobench_contracts::{Engine, Input, PinId, Span, Stop, Time, Volt};

/// A strip that is fed, and the time on its wire.
struct Desk {
    strip: Coded,
    pixels: Pixels,
    at: Time,
}

impl Desk {
    fn new() -> Self {
        let pixels = eight_lights();
        let mut desk = Self {
            strip: Strip::new(&pixels),
            pixels,
            at: Time::ZERO,
        };
        desk.pin(Strip::GND, 0.0);
        desk.pin(Strip::VCC, 5.0);
        desk.pin(Strip::DIN, 0.0);
        desk
    }

    fn pin(&mut self, pin: PinId, volts: f64) {
        let voltage = Some(Volt(volts));
        self.strip
            .apply(self.at, Input::Pin { pin, voltage })
            .unwrap();
    }

    /// The wire high for `high` nanoseconds and low for `low`.
    fn pulse(&mut self, high: u64, low: u64) {
        self.pin(Strip::DIN, 5.0);
        self.at = self.at + Span::from_ns(high);
        self.pin(Strip::DIN, 0.0);
        self.at = self.at + Span::from_ns(low);
    }

    /// Bytes as the datasheet has them, the first bit first.
    fn send(&mut self, bytes: &[u8]) {
        for byte in bytes {
            for bit in (0..8).rev() {
                if byte >> bit & 1 == 1 {
                    self.pulse(800, 450);
                } else {
                    self.pulse(400, 850);
                }
            }
        }
    }

    /// Time goes by with the wire as it is.
    fn rest(&mut self, us: u64) {
        self.at = self.at + Span::from_us(us);
        let mut out = Vec::new();
        let stop = self.strip.advance(self.at, &mut out).unwrap();
        assert_eq!((stop, out.len()), (Stop::Deadline, 0));
    }
}

#[test]
fn a_bit_is_how_long_the_wire_is_high_and_green_comes_first() {
    let mut desk = Desk::new();
    desk.send(&[0x12, 0xa5, 0xff]);
    desk.rest(60);
    let mut colors = [[0; 3]; 8];
    colors[0] = [0xa5, 0x12, 0xff];
    assert_eq!(desk.pixels.colors(), colors);
    assert_eq!((desk.pixels.shows(), desk.pixels.strays()), (1, 0));
}

#[test]
fn nothing_shows_until_the_wire_rests_for_fifty_microseconds() {
    let mut desk = Desk::new();
    desk.send(&[1, 2, 3, 4, 5, 6]);
    desk.rest(48);
    assert_eq!(desk.pixels.colors(), [[0; 3]; 8]);
    assert_eq!(
        desk.strip.next_event(),
        Some(desk.at + Span::from_ns(1_150))
    );
    desk.rest(2);
    assert_eq!(desk.pixels.colors()[..2], [[2, 1, 3], [5, 4, 6]]);
    // And then it has nothing left to do.
    assert_eq!(desk.strip.next_event(), None);
    // A wire that goes up again in time shows nothing either.
    desk.send(&[9, 9, 9]);
    desk.rest(40);
    desk.send(&[7, 7, 7]);
    desk.rest(40);
    assert_eq!(
        (desk.pixels.colors()[0], desk.pixels.shows()),
        ([2, 1, 3], 1)
    );
    desk.rest(10);
    assert_eq!(desk.pixels.colors()[..2], [[9, 9, 9], [7, 7, 7]]);
}

#[test]
fn the_ninth_color_goes_out_of_the_other_end() {
    let mut desk = Desk::new();
    let sent: Vec<u8> = (1..=27).collect();
    desk.send(&sent);
    desk.rest(60);
    let colors = desk.pixels.colors();
    assert_eq!((colors[0], colors[7]), ([2, 1, 3], [23, 22, 24]));
}

#[test]
fn what_comes_after_it_showed_is_for_the_first_light_and_the_rest_keep_theirs() {
    let mut desk = Desk::new();
    // A third of a color and a rest: nothing to show, and none of it kept.
    desk.send(&[0xff]);
    desk.rest(60);
    assert_eq!((desk.pixels.shows(), desk.strip.next_event()), (0, None));
    desk.send(&[10, 20, 30, 40, 50, 60]);
    desk.rest(60);
    assert_eq!(desk.pixels.colors()[0], [20, 10, 30]);
    desk.send(&[1, 2, 3]);
    // A light with fewer than its 24 bits keeps what it had.
    desk.send(&[0xff, 0xff]);
    desk.rest(60);
    assert_eq!(desk.pixels.colors()[..3], [[2, 1, 3], [50, 40, 60], [0; 3]]);
    assert_eq!(desk.pixels.shows(), 2);
    // And those 16 bits are not the start of what comes next.
    desk.send(&[4, 5, 6]);
    desk.rest(60);
    assert_eq!(desk.pixels.colors()[0], [5, 4, 6]);
}

#[test]
fn a_pulse_within_150_nanoseconds_of_the_datasheet_counts_and_past_that_is_a_stray() {
    // The first light is green by its top bit alone.
    let green = |highs: [u64; 2]| {
        let mut desk = Desk::new();
        desk.pulse(highs[0], 1_250 - highs[0]);
        for _ in 1..24 {
            desk.pulse(highs[1], 1_250 - highs[1]);
        }
        desk.rest(60);
        let [red, green, blue] = desk.pixels.colors()[0];
        assert_eq!((red, blue & 0xfe), (0, 0), "{highs:?}");
        (green >> 7, desk.pixels.strays(), desk.pixels.stray())
    };
    assert_eq!(green([650, 250]), (1, 0, None));
    assert_eq!(green([950, 550]), (1, 0, None));
    assert_eq!(green([250, 400]), (0, 0, None));
    assert_eq!(green([550, 400]), (0, 0, None));
    // Past them the chip still takes a short pulse for a 0 and a long
    // one for a 1, and it is told.
    assert_eq!(green([625, 400]), (1, 1, Some(Span::from_ns(625))));
    assert_eq!(green([575, 400]), (0, 1, Some(Span::from_ns(575))));
    assert_eq!(green([187, 400]), (0, 1, Some(Span::from_ns(187))));
    // What a program that takes 4 µs to turn a pin does: all ones.
    let mut desk = Desk::new();
    for _ in 0..24 {
        desk.pulse(4_000, 4_000);
    }
    desk.rest(60);
    assert_eq!(desk.pixels.colors()[0], [255; 3]);
    assert_eq!(desk.pixels.strays(), 24);
    assert_eq!(desk.pixels.stray(), Some(Span::from_us(4)));
    // And one that blinks: it is told for how long, and it is long.
    desk.pulse(250_300_000, 0);
    desk.rest(60);
    assert_eq!(desk.pixels.strays(), 25);
    assert_eq!(desk.pixels.stray(), Some(Span::from_ns(250_300_000)));
}

#[test]
fn a_wire_that_does_not_reach_seven_tenths_of_the_supply_is_not_high() {
    let mut desk = Desk::new();
    // A pin of 3.3 V, with the strip fed from 5 V.
    for _ in 0..24 {
        desk.pin(Strip::DIN, 3.3);
        desk.at = desk.at + Span::from_ns(800);
        desk.pin(Strip::DIN, 0.0);
        desk.at = desk.at + Span::from_ns(450);
    }
    desk.rest(60);
    assert_eq!((desk.pixels.colors()[0], desk.pixels.shows()), ([0; 3], 0));
    // Once high, it is high until it is under three tenths.
    desk.pin(Strip::DIN, 3.5);
    desk.at = desk.at + Span::from_ns(400);
    desk.pin(Strip::DIN, 2.0);
    desk.at = desk.at + Span::from_ns(400);
    desk.pin(Strip::DIN, 1.5);
    desk.at = desk.at + Span::from_ns(450);
    for _ in 1..24 {
        desk.pulse(400, 850);
    }
    desk.rest(60);
    assert_eq!(desk.pixels.colors()[0], [0, 0x80, 0]);
}

#[test]
fn it_goes_dark_and_forgets_when_its_supply_goes() {
    let mut desk = Desk::new();
    desk.send(&[255; 24]);
    desk.rest(60);
    assert_eq!(desk.pixels.colors(), [[255; 3]; 8]);
    desk.send(&[1, 1, 1]);
    desk.pin(Strip::VCC, 3.0);
    assert_eq!(desk.pixels.colors(), [[0; 3]; 8]);
    assert_eq!(desk.strip.next_event(), None);
    desk.pin(Strip::VCC, 5.0);
    desk.rest(100);
    assert_eq!(
        (desk.pixels.colors(), desk.pixels.shows()),
        (vec![[0; 3]; 8], 0)
    );
    desk.send(&[0, 9, 0]);
    desk.rest(60);
    assert_eq!(desk.pixels.colors()[0], [9, 0, 0]);
}

#[test]
fn it_takes_a_milliampere_a_light_asleep_and_sixty_more_for_each_that_is_white() {
    let mut desk = Desk::new();
    assert!((desk.pixels.amperes() - 0.008).abs() < 1e-9);
    desk.send(&[255, 255, 255, 0, 255, 0]);
    desk.rest(60);
    assert!((desk.pixels.amperes() - 0.088).abs() < 1e-9);
    desk.strip.reset();
    assert!((desk.pixels.amperes() - 0.008).abs() < 1e-9);
    assert_eq!(desk.pixels.shows(), 0);
}
