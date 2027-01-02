//! The display on a bench, with a master that talks to it as the usual
//! library does.

mod wires;

use behaviour::{Lcd, Screen};
use protobench_contracts::{Ohm, Span, Time, Volt};
use protobench_core::{Bench, BenchError, NetId};
use protobench_parts::Load;
use wires::{Master, Script, bytes, quarters};

const RS: u8 = 0x01;
const RW: u8 = 0x02;
const E: u8 = 0x04;
const LIGHT: u8 = 0x08;

/// A display, a master and the two pull-ups.
struct Desk {
    bench: Bench,
    sda: NetId,
    screen: Screen,
    looks: Vec<Time>,
}

impl Desk {
    fn new(script: &Script) -> Self {
        Self::fed_with(script, 5.0)
    }

    fn fed_with(script: &Script, volts: f64) -> Self {
        let mut bench = Bench::new();
        let screen = Screen::new([16, 2]);
        let lcd = bench.add(Lcd::new(&screen));
        let master = bench.add(Master::new(script));
        let [ground, supply, sda, scl] = ["GND", "5V", "SDA", "SCL"].map(|name| bench.net(name));
        for (net, pin) in [
            (ground, Lcd::GND),
            (supply, Lcd::VCC),
            (sda, Lcd::SDA),
            (scl, Lcd::SCL),
        ] {
            bench.connect(net, lcd, pin).unwrap();
        }
        bench.connect(sda, master, Master::SDA).unwrap();
        bench.connect(scl, master, Master::SCL).unwrap();
        for (net, volts, ohms) in [
            (ground, 0.0, 0.05),
            (supply, volts, 0.05),
            (sda, 5.0, 4_700.0),
            (scl, 5.0, 4_700.0),
        ] {
            let load = bench.add(Load::new(Volt(volts), Ohm(ohms)));
            bench.connect(net, load, Load::PIN).unwrap();
        }
        Self {
            bench,
            sda,
            screen,
            looks: script.looks.clone(),
        }
    }

    fn volts(&self) -> f64 {
        self.bench.voltage(self.sda).unwrap().0
    }

    /// Runs the whole script: the bytes that went over the bus, each with
    /// whether it was answered.
    fn run(&mut self) -> Result<Vec<(u8, bool)>, BenchError> {
        let mut levels = Vec::new();
        for at in self.looks.clone() {
            self.bench.run_until(at)?;
            levels.push(self.volts() > 2.5);
        }
        self.bench.run_until(self.bench.now() + Span::from_ms(1))?;
        Ok(bytes(&levels))
    }

    fn lines(&self) -> Vec<String> {
        self.screen.lines()
    }

    /// The dots of the character in a place, row by row from the top, the
    /// left dot in bit 4.
    fn dots(&self, line: usize, column: usize) -> [u8; 8] {
        std::array::from_fn(|row| {
            let dot = |x| u8::from(self.screen.dot(column * 5 + x, line * 8 + row)) << (4 - x);
            (0..5).map(dot).sum()
        })
    }
}

/// Half a byte to the display, with a pulse of E, in one write.
fn half(script: &mut Script, half: u8, select: u8) {
    let port = half << 4 | select | LIGHT;
    script.write(Lcd::ADDRESS, &[port | E, port]);
}

fn whole(script: &mut Script, byte: u8, select: u8) {
    half(script, byte >> 4, select);
    half(script, byte & 0x0f, select);
}

/// An instruction, and the time the display takes with it.
fn command(script: &mut Script, byte: u8) {
    whole(script, byte, 0);
    script.wait(Span::from_us(if byte < 4 { 2_000 } else { 50 }));
}

fn text(script: &mut Script, text: &str) {
    for byte in text.bytes() {
        whole(script, byte, RS);
    }
}

/// What the usual library does first: three times 8 bits, then 4, two
/// lines, on, clear, left to right.
fn begun() -> Script {
    let mut script = Script::default();
    script.wait(Span::from_ms(50));
    for pause in [4_500, 4_500, 150] {
        half(&mut script, 0x3, 0);
        script.wait(Span::from_us(pause));
    }
    half(&mut script, 0x2, 0);
    for byte in [0x28, 0x0c, 0x01, 0x06] {
        command(&mut script, byte);
    }
    script
}

fn told(error: &BenchError) -> String {
    error.to_string()
}

#[test]
fn it_answers_to_its_address_and_to_no_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(1));
    script.write(Lcd::ADDRESS, &[LIGHT]);
    script.write(Lcd::ADDRESS - 1, &[LIGHT]);
    script.write(Lcd::ADDRESS, &[0x00]);
    let mut desk = Desk::new(&script);
    let went = desk.run().unwrap();
    let expected = [
        (0x4e, true),
        (0x08, true),
        (0x4c, false),
        (0x08, false),
        (0x4e, true),
        (0x00, true),
    ];
    assert_eq!(went, expected);
}

#[test]
fn it_answers_a_little_after_the_clock_falls_and_pulls_hard() {
    let mut script = Script::default();
    script.wait(Span::from_ms(1));
    script.write(Lcd::ADDRESS, &[]);
    let mut desk = Desk::new(&script);
    // The clock falls for the eighth time 34 quarters after the START. The
    // master still holds SDA low then, for the last bit of the address, and
    // for a quarter more: 25 Ω against the 4.7 kΩ that pulls up.
    let fell = Time::ZERO + Span::from_ms(1) + quarters(34);
    let low = |ohms: f64| 5.0 * ohms / (4_700.0 + ohms);
    let at = |desk: &mut Desk, at: Time, volts: f64| {
        desk.bench.run_until(at).unwrap();
        assert!((desk.volts() - volts).abs() < 1e-6, "{}", desk.volts());
    };
    at(&mut desk, fell + Span::from_ns(299), low(25.0));
    // Then the two pull together, and then the display alone, with 50 Ω.
    at(&mut desk, fell + Span::from_ns(300), low(50.0 / 3.0));
    at(&mut desk, fell + quarters(1), low(50.0));
    // It lets go after the ninth clock.
    let fell = fell + quarters(4);
    at(&mut desk, fell + Span::from_ns(299), low(50.0));
    at(&mut desk, fell + Span::from_ns(300), 5.0);
}

#[test]
fn it_shows_what_is_written_to_it() {
    let mut script = begun();
    text(&mut script, "Hello, world!");
    command(&mut script, 0xc0);
    for byte in *b"20 \xdfC  100%" {
        whole(&mut script, byte, RS);
    }
    let mut desk = Desk::new(&script);
    let went = desk.run().unwrap();
    assert!(went.iter().all(|(_, answered)| *answered));
    assert_eq!(desk.lines(), ["Hello, world!   ", "20 °C  100%     "]);
    assert!(desk.screen.is_lit());
    // An H, an e, and nothing where nothing was written.
    assert_eq!(
        desk.dots(0, 0),
        [0x11, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11, 0]
    );
    assert_eq!(desk.dots(0, 1), [0, 0, 0x0e, 0x11, 0x1f, 0x10, 0x0e, 0]);
    assert_eq!(desk.dots(1, 15), [0; 8]);
    // The second line is the lower half of the glass.
    assert_eq!(
        desk.dots(1, 0),
        [0x0e, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1f, 0]
    );
}

#[test]
fn it_takes_the_bytes_one_write_each_as_the_library_sends_them() {
    let mut script = Script::default();
    script.wait(Span::from_ms(50));
    let each = |script: &mut Script, half: u8, select: u8| {
        let port = half << 4 | select | LIGHT;
        for port in [port, port | E, port] {
            script.write(Lcd::ADDRESS, &[port]);
        }
    };
    for pause in [4_500, 4_500, 150] {
        each(&mut script, 0x3, 0);
        script.wait(Span::from_us(pause));
    }
    each(&mut script, 0x2, 0);
    for byte in [0x28, 0x0c, 0x01, 0x06] {
        each(&mut script, byte >> 4, 0);
        each(&mut script, byte & 0x0f, 0);
        script.wait(Span::from_ms(2));
    }
    for byte in *b"Ok" {
        each(&mut script, byte >> 4, RS);
        each(&mut script, byte & 0x0f, RS);
    }
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    assert_eq!(desk.lines()[0], "Ok              ");
}

#[test]
fn the_light_behind_it_follows_its_bit() {
    let mut script = Script::default();
    script.wait(Span::from_ms(1));
    script.write(Lcd::ADDRESS, &[0x00]);
    script.wait(Span::from_ms(1));
    script.write(Lcd::ADDRESS, &[LIGHT]);
    let mut desk = Desk::new(&script);
    // The pins of the adapter start high.
    desk.bench
        .run_until(Time::ZERO + Span::from_us(900))
        .unwrap();
    assert!(desk.screen.is_lit());
    desk.bench
        .run_until(Time::ZERO + Span::from_us(1_900))
        .unwrap();
    assert!(!desk.screen.is_lit());
    desk.run().unwrap();
    assert!(desk.screen.is_lit());
}

#[test]
fn with_too_little_to_feed_it_it_is_not_there() {
    let mut script = begun();
    text(&mut script, "Hello");
    let mut desk = Desk::fed_with(&script, 3.3);
    let went = desk.run().unwrap();
    assert!(went.iter().all(|(_, answered)| !*answered));
    assert_eq!(desk.lines(), [" ".repeat(16), " ".repeat(16)]);
    assert!(!desk.screen.is_lit());
}

#[test]
fn the_cursor_is_a_line_under_the_next_place_and_it_blinks() {
    let mut script = begun();
    text(&mut script, "Hi");
    command(&mut script, 0x0f);
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    // Power came at zero, and the blinking counts from there.
    let turn = |turns: u64| Time::ZERO + Span::from_ps(turns * Lcd::BLINK.as_ps());
    let before = Span::from_ps(Lcd::BLINK.as_ps() - 1);
    desk.bench.run_until(turn(2)).unwrap();
    assert_eq!(desk.dots(0, 2), [0, 0, 0, 0, 0, 0, 0, 0x1f]);
    desk.bench.run_until(turn(2) + before).unwrap();
    assert_eq!(desk.dots(0, 2), [0, 0, 0, 0, 0, 0, 0, 0x1f]);
    desk.bench.run_until(turn(3)).unwrap();
    assert_eq!(desk.dots(0, 2), [0x1f; 8]);
    desk.bench.run_until(turn(4)).unwrap();
    assert_eq!(desk.dots(0, 2), [0, 0, 0, 0, 0, 0, 0, 0x1f]);
    // Nothing else moves.
    assert_eq!(desk.dots(0, 1), [0x04, 0, 0x0c, 0x04, 0x04, 0x04, 0x0e, 0]);
}

#[test]
fn the_glass_is_a_window_on_a_longer_text() {
    let mut script = begun();
    text(&mut script, "0123456789abcdefghij");
    command(&mut script, 0xc0);
    text(&mut script, "second");
    // The text goes left twice, then right once.
    for byte in [0x18, 0x18, 0x1c] {
        command(&mut script, byte);
    }
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    assert_eq!(desk.lines(), ["123456789abcdefg", "econd           "]);
}

#[test]
fn it_goes_home_and_clears() {
    let mut script = begun();
    text(&mut script, "abcdef");
    command(&mut script, 0x18);
    // Home: the window back, the text kept, and writing from the start.
    command(&mut script, 0x02);
    text(&mut script, "AB");
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    assert_eq!(desk.lines()[0], "ABcdef          ");

    command(&mut script, 0x01);
    text(&mut script, "x");
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    assert_eq!(
        desk.lines(),
        [format!("x{}", " ".repeat(15)), " ".repeat(16)]
    );
}

#[test]
fn it_writes_backwards_and_follows_what_is_written() {
    let mut script = begun();
    command(&mut script, 0x80 | 5);
    // Right to left.
    command(&mut script, 0x04);
    text(&mut script, "abc");
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    assert_eq!(desk.lines()[0], "   cba          ");

    // Left to right, the display going along: what is written stays put
    // under the eye, and what was there goes left.
    command(&mut script, 0x80 | 6);
    command(&mut script, 0x07);
    text(&mut script, "de");
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    assert_eq!(desk.lines()[0], " cbade          ");
}

#[test]
fn turned_off_it_keeps_what_it_has() {
    let mut script = begun();
    text(&mut script, "kept");
    command(&mut script, 0x08);
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    assert_eq!(desk.lines()[0], " ".repeat(16));
    assert_eq!(desk.dots(0, 0), [0; 8]);

    command(&mut script, 0x0c);
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    assert_eq!(desk.lines()[0], "kept            ");
}

#[test]
fn a_program_draws_its_own_characters() {
    let heart = [0x00, 0x0a, 0x1f, 0x1f, 0x1f, 0x0e, 0x04, 0x00];
    let mut script = begun();
    // The second of the eight.
    command(&mut script, 0x40 | 8);
    for row in heart {
        whole(&mut script, row, RS);
    }
    command(&mut script, 0x80);
    whole(&mut script, 1, RS);
    // It is there under 9 too.
    whole(&mut script, 9, RS);
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    assert_eq!(desk.dots(0, 0), heart);
    assert_eq!(desk.dots(0, 1), heart);
    assert_eq!(&desk.lines()[0][..6], "\u{fffd}\u{fffd}");
}

#[test]
fn with_one_line_the_second_stays_empty() {
    let mut script = begun();
    command(&mut script, 0x20);
    text(&mut script, "one");
    command(&mut script, 0x80 | 0x40);
    text(&mut script, "far");
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    assert_eq!(
        desk.lines(),
        [format!("one{}", " ".repeat(13)), " ".repeat(16)]
    );
    // It is one line of 80: what was written at 0x40 is 64 places along.
    for _ in 0..64 {
        command(&mut script, 0x18);
    }
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    assert_eq!(desk.lines()[0], "far             ");
}

#[test]
fn it_tells_whether_it_is_busy_and_where_it_is() {
    let mut script = begun();
    text(&mut script, "abc");
    // Clear, and ask at once: RW up, the data pins let go, E up.
    whole(&mut script, 0x01, 0);
    let asks = 0xf0 | LIGHT | RW;
    let ask = |script: &mut Script| {
        for _ in 0..2 {
            script.write(Lcd::ADDRESS, &[asks | E]);
            script.read(Lcd::ADDRESS, 1);
            script.write(Lcd::ADDRESS, &[asks]);
        }
    };
    ask(&mut script);
    script.wait(Span::from_ms(2));
    text(&mut script, "abcde");
    script.wait(Span::from_us(50));
    ask(&mut script);
    // What is at 0x45 comes back the same way, with RS up.
    command(&mut script, 0x80 | 0x45);
    text(&mut script, "Z");
    command(&mut script, 0x80 | 0x45);
    for _ in 0..2 {
        script.write(Lcd::ADDRESS, &[asks | RS | E]);
        script.read(Lcd::ADDRESS, 1);
        script.write(Lcd::ADDRESS, &[asks | RS]);
    }
    script.wait(Span::from_us(50));
    ask(&mut script);
    let mut desk = Desk::new(&script);
    let went = desk.run().unwrap();
    // What the master read: the bytes after each address with its last bit up.
    let read: Vec<u8> = went
        .windows(2)
        .filter(|pair| pair[0] == (0x4f, true))
        .map(|pair| pair[1].0 >> 4)
        .collect();
    let halves: Vec<u8> = read.chunks(2).map(|pair| pair[0] << 4 | pair[1]).collect();
    // Busy at address 0; free at 5; a Z; and free at 0x46, one further.
    assert_eq!(halves, [0x80, 0x05, b'Z', 0x46]);
}

#[test]
fn written_to_while_busy_it_stops_the_run() {
    let mut script = begun();
    whole(&mut script, 0x01, 0);
    text(&mut script, "a");
    let error = Desk::new(&script).run().unwrap_err();
    assert_eq!(
        told(&error),
        "lcd-i2c: not simulated: the display written to while it is busy clearing or going \
         home, which takes 1.52 ms"
    );

    // And so does one that does not wait for it to start.
    let mut script = Script::default();
    script.wait(Span::from_ms(5));
    half(&mut script, 0x3, 0);
    let error = Desk::new(&script).run().unwrap_err();
    assert!(
        told(&error).contains("starting, which takes 10 ms"),
        "{error}"
    );
}

#[test]
fn a_character_it_does_not_draw_stops_the_run() {
    let mut script = begun();
    whole(&mut script, 0xb1, RS);
    let error = Desk::new(&script).run().unwrap_err();
    assert!(
        told(&error).contains("the character 0xb1 of the display"),
        "{error}"
    );

    let mut script = begun();
    command(&mut script, 0x24);
    let error = Desk::new(&script).run().unwrap_err();
    assert!(told(&error).contains("5 × 10"), "{error}");
}

#[test]
fn every_character_it_draws_fits_its_place() {
    // Nothing in the row of the cursor, and nothing but the letters with a
    // tail below the line of the others.
    let script = begun();
    let all: Vec<u8> = (0x20..=0x7f).collect();
    let mut shown = Vec::new();
    for sixteen in all.chunks(16) {
        let mut script = script.clone();
        for byte in sixteen {
            whole(&mut script, *byte, RS);
        }
        let mut desk = Desk::new(&script);
        desk.run().unwrap();
        shown.extend((0..16).map(|column| desk.dots(0, column)));
    }
    assert_eq!(shown.len(), 96);
    for (byte, dots) in all.iter().zip(&shown) {
        assert_eq!(dots[7], 0, "{byte:#04x}");
        let is_empty = dots.iter().all(|row| *row == 0);
        assert_eq!(is_empty, *byte == b' ', "{byte:#04x}");
    }
    // No two alike.
    for (n, dots) in shown.iter().enumerate() {
        assert!(!shown[..n].contains(dots), "{:#04x}", all[n]);
    }
}
