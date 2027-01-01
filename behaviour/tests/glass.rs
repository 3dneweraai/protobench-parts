//! What the glass of the display of dots shows of what it is sent.

use behaviour::{Coded, Oled, Panel};
use protobench_contracts::{
    Drive, Engine, EngineError, Input, Output, PinId, Span, Stop, Time, Volt,
};

/// How long the tests take for a quarter of a clock: the fastest the chip
/// answers in.
const QUARTER: Span = Span::from_ns(400);

/// A display with power, alone on its two wires.
struct Alone {
    oled: Coded,
    /// The clock is down, or the bus is free.
    at: Time,
    /// Whether it holds SDA low.
    holds: bool,
}

impl Alone {
    fn pin(&mut self, pin: PinId, volts: f64) -> Result<(), EngineError> {
        let voltage = Some(Volt(volts));
        self.oled.apply(self.at, Input::Pin { pin, voltage })
    }

    /// Time goes by, and what it does to SDA in it.
    fn wait(&mut self, span: Span) -> Result<(), EngineError> {
        self.at = self.at + span;
        let mut out = Vec::new();
        while self.oled.advance(self.at, &mut out)? != Stop::Deadline {}
        for output in out {
            let Output::Drive { pin, drive } = output else {
                panic!("{output:?}");
            };
            assert_eq!(pin, Oled::SDA);
            self.holds = drive != Drive::HighZ;
        }
        Ok(())
    }

    /// One clock with SDA at this level. Whether it was high.
    fn bit(&mut self, high: bool) -> Result<bool, EngineError> {
        self.wait(QUARTER)?;
        let is_high = high && !self.holds;
        self.pin(Oled::SDA, if is_high { 5.0 } else { 0.0 })?;
        self.wait(QUARTER)?;
        self.pin(Oled::SCL, 5.0)?;
        self.wait(QUARTER)?;
        self.pin(Oled::SCL, 0.0)?;
        Ok(is_high)
    }

    /// Whether it answered.
    fn send(&mut self, byte: u8) -> Result<bool, EngineError> {
        for bit in (0..8).rev() {
            self.bit(byte >> bit & 1 == 1)?;
        }
        Ok(!self.bit(true)?)
    }

    fn start(&mut self, reads: bool) -> Result<bool, EngineError> {
        self.pin(Oled::SDA, 0.0)?;
        self.wait(QUARTER)?;
        self.pin(Oled::SCL, 0.0)?;
        self.send(Oled::ADDRESS << 1 | u8::from(reads))
    }

    fn stop(&mut self) -> Result<(), EngineError> {
        self.wait(QUARTER)?;
        self.pin(Oled::SDA, 0.0)?;
        self.wait(QUARTER)?;
        self.pin(Oled::SCL, 5.0)?;
        self.wait(QUARTER)?;
        self.pin(Oled::SDA, 5.0)?;
        self.wait(QUARTER)
    }

    /// The byte it says to who reads.
    fn give(&mut self) -> u8 {
        assert!(self.start(true).unwrap());
        let bits: Vec<bool> = (0..8).map(|_| self.bit(true).unwrap()).collect();
        self.bit(true).unwrap();
        self.stop().unwrap();
        bits.iter().fold(0, |byte, bit| byte << 1 | u8::from(*bit))
    }
}

fn fed() -> (Alone, Panel) {
    let panel = Panel::new();
    let mut alone = Alone {
        oled: Oled::new(&panel),
        at: Time::ZERO,
        holds: false,
    };
    for (pin, volts) in [
        (Oled::GND, 0.0),
        (Oled::VCC, 5.0),
        (Oled::SDA, 5.0),
        (Oled::SCL, 5.0),
    ] {
        alone.pin(pin, volts).unwrap();
    }
    alone.wait(QUARTER).unwrap();
    (alone, panel)
}

/// One talk: who is called, a control byte, and the bytes after it.
fn talk(oled: &mut Alone, control: u8, bytes: &[u8]) -> Result<(), EngineError> {
    assert!(oled.start(false)?);
    assert!(oled.send(control)?);
    for byte in bytes {
        assert!(oled.send(*byte)?);
    }
    oled.stop()
}

fn commands(oled: &mut Alone, bytes: &[u8]) {
    talk(oled, 0x00, bytes).unwrap();
}

/// What the library of Adafruit sends when it begins, for a glass of 128
/// by 64 that makes its own voltage.
const ADAFRUIT: [u8; 25] = [
    0xae, 0xd5, 0x80, 0xa8, 0x3f, 0xd3, 0x00, 0x40, 0x8d, 0x14, 0x20, 0x00, 0xa1, 0xc8, 0xda, 0x12,
    0x81, 0xcf, 0xd9, 0xf1, 0xdb, 0x40, 0xa4, 0xa6, 0x2e,
];

/// And what U8g2 sends for the same glass, which then writes page by
/// page.
const U8G2: [u8; 25] = [
    0xae, 0xd5, 0x80, 0xa8, 0x3f, 0xd3, 0x00, 0x40, 0x8d, 0x14, 0x20, 0x00, 0xa1, 0xc8, 0xda, 0x12,
    0x81, 0xcf, 0xd9, 0xf1, 0xdb, 0x40, 0x2e, 0xa4, 0xa6,
];

/// Clears all of the memory, as a library does before it shows anything.
fn clear(oled: &mut Alone) {
    commands(oled, &[0x20, 0x00, 0x22, 0x00, 0xff, 0x21, 0x00, 0x7f]);
    for _ in 0..32 {
        talk(oled, 0x40, &[0; 32]).unwrap();
    }
}

#[test]
fn what_a_library_sends_at_the_start_is_taken_and_the_glass_comes_on() {
    for start in [ADAFRUIT, U8G2] {
        let (mut oled, panel) = fed();
        assert!(!panel.is_on() && panel.count() == 0);
        commands(&mut oled, &start);
        clear(&mut oled);
        commands(&mut oled, &[0xaf]);
        assert!(panel.is_on() && panel.count() == 0);
        // As bright as 0xCF of 0xFF.
        assert!((panel.brightness() - 208.0 / 256.0).abs() < 1e-6);
    }
    // Each command alone in its talk, as U8g2 sends them, is the same.
    let (mut oled, panel) = fed();
    for byte in U8G2 {
        talk(&mut oled, 0x80, &[byte]).unwrap();
    }
    clear(&mut oled);
    commands(&mut oled, &[0xaf]);
    assert!(panel.is_on() && panel.count() == 0);
}

#[test]
fn a_byte_is_eight_dots_down_with_the_lowest_at_the_top() {
    let (mut oled, panel) = fed();
    commands(&mut oled, &ADAFRUIT);
    clear(&mut oled);
    commands(&mut oled, &[0xaf]);
    // The third page, from the eleventh column on.
    commands(&mut oled, &[0x22, 2, 7, 0x21, 10, 127]);
    talk(&mut oled, 0x40, &[0x01, 0x80, 0x05]).unwrap();
    let lit: Vec<(usize, usize)> = (0..64)
        .flat_map(|y| (0..128).map(move |x| (x, y)))
        .filter(|(x, y)| panel.dot(*x, *y))
        .collect();
    assert_eq!(lit, [(10, 16), (12, 16), (12, 18), (11, 23)]);
    assert_eq!(panel.count(), 4);
    assert_eq!(panel.bounds(), Some([10, 16, 12, 23]));
    assert_eq!(panel.drawn()[0], "#.#");
    assert_eq!(panel.drawn()[7], ".#.");
}

#[test]
fn bytes_go_along_a_page_and_down_or_down_the_pages_and_along() {
    let (mut oled, panel) = fed();
    commands(&mut oled, &ADAFRUIT);
    clear(&mut oled);
    commands(&mut oled, &[0xaf]);
    // A window of three columns and two pages: along, the fourth byte is
    // under the first.
    commands(&mut oled, &[0x20, 0, 0x21, 4, 6, 0x22, 1, 2]);
    talk(&mut oled, 0x40, &[1, 1, 1, 1]).unwrap();
    let lit = |panel: &Panel| -> Vec<(usize, usize)> {
        let all = (0..64).flat_map(|y| (0..128).map(move |x| (x, y)));
        all.filter(|(x, y)| panel.dot(*x, *y)).collect()
    };
    assert_eq!(lit(&panel), [(4, 8), (5, 8), (6, 8), (4, 16)]);
    // After the last of the window comes its first again.
    talk(&mut oled, 0x40, &[0, 0, 3]).unwrap();
    assert_eq!(lit(&panel), [(4, 8), (5, 8), (6, 8), (4, 9), (4, 16)]);

    // Down, the third byte is beside the first.
    clear(&mut oled);
    commands(&mut oled, &[0x20, 1, 0x21, 4, 6, 0x22, 1, 2]);
    talk(&mut oled, 0x40, &[1, 1, 1]).unwrap();
    assert_eq!(lit(&panel), [(4, 8), (5, 8), (4, 16)]);

    // Page by page, as U8g2 writes: a page and a column by their own
    // commands, and the column goes around on the same page.
    clear(&mut oled);
    commands(&mut oled, &[0x20, 2, 0xb3, 0x0e, 0x17]);
    talk(&mut oled, 0x40, &[1, 1, 1]).unwrap();
    assert_eq!(lit(&panel), [(0, 24), (126, 24), (127, 24)]);
}

#[test]
fn nothing_shines_before_the_pump_and_the_glass_are_on() {
    let (mut oled, panel) = fed();
    commands(&mut oled, &[0xa1, 0xc8]);
    clear(&mut oled);
    talk(&mut oled, 0x40, &[0xff]).unwrap();
    // On, with no pump: this module has no other voltage for its dots.
    commands(&mut oled, &[0xaf]);
    assert!(!panel.is_on() && panel.count() == 0);
    commands(&mut oled, &[0x8d, 0x14]);
    assert!(panel.is_on());
    assert_eq!(panel.count(), 8);
    commands(&mut oled, &[0xae]);
    assert!(!panel.is_on() && panel.count() == 0);
    // Off, it kept what was written.
    commands(&mut oled, &[0xaf]);
    assert_eq!(panel.count(), 8);
}

#[test]
fn what_is_in_its_memory_when_power_comes_is_noise() {
    let (mut oled, panel) = fed();
    commands(&mut oled, &ADAFRUIT);
    commands(&mut oled, &[0xaf]);
    // About half of the dots, here and there.
    let count = panel.count();
    assert!((3_500..4_700).contains(&count), "{count}");
    // And the same noise at every power-on.
    let (mut again, other) = fed();
    commands(&mut again, &ADAFRUIT);
    commands(&mut again, &[0xaf]);
    assert_eq!(panel.dots(), other.dots());
}

#[test]
fn the_picture_turns_over_and_inverts_and_lights_whole() {
    let (mut oled, panel) = fed();
    commands(&mut oled, &ADAFRUIT);
    clear(&mut oled);
    commands(&mut oled, &[0xaf, 0x22, 0, 7, 0x21, 0, 127]);
    talk(&mut oled, 0x40, &[0x03]).unwrap();
    assert_eq!(panel.bounds(), Some([0, 0, 0, 1]));
    // The rows from the first to the last: upside down at once.
    commands(&mut oled, &[0xc0]);
    assert_eq!(panel.bounds(), Some([0, 62, 0, 63]));
    commands(&mut oled, &[0xc8]);
    // The columns the other way: only for what is written after it.
    commands(&mut oled, &[0xa0]);
    assert_eq!(panel.bounds(), Some([0, 0, 0, 1]));
    commands(&mut oled, &[0x22, 0, 7, 0x21, 0, 127]);
    talk(&mut oled, 0x40, &[0x03]).unwrap();
    assert_eq!(panel.bounds(), Some([0, 0, 127, 1]));
    commands(&mut oled, &[0xa7]);
    assert_eq!(panel.count(), 8192 - 4);
    commands(&mut oled, &[0xa6, 0xa5]);
    assert_eq!(panel.count(), 8192);
    commands(&mut oled, &[0xa4]);
    // From the third row of the memory on: the picture goes up by two.
    commands(&mut oled, &[0x42]);
    assert_eq!(panel.bounds(), Some([0, 62, 127, 63]));
}

#[test]
fn it_scrolls_by_itself_a_column_at_a_time_until_it_is_told_to_stop() {
    let (mut oled, panel) = fed();
    commands(&mut oled, &ADAFRUIT);
    clear(&mut oled);
    commands(&mut oled, &[0xaf, 0x22, 0, 7, 0x21, 126, 127]);
    // Two dots at the right end of the first page, and one of the third.
    talk(&mut oled, 0x40, &[0x01, 0x01]).unwrap();
    commands(&mut oled, &[0x22, 2, 7, 0x21, 0, 127]);
    talk(&mut oled, 0x40, &[0x01]).unwrap();
    let lit = |panel: &Panel| -> Vec<(usize, usize)> {
        let all = (0..64).flat_map(|y| (0..128).map(move |x| (x, y)));
        all.filter(|(x, y)| panel.dot(*x, *y)).collect()
    };
    assert_eq!(lit(&panel), [(126, 0), (127, 0), (0, 16)]);
    let after = |oled: &mut Alone, steps: usize| {
        for _ in 0..steps {
            let due = oled.oled.next_event().unwrap() - oled.at;
            oled.wait(due).unwrap();
        }
    };
    // As Adafruit sends it: to the right, the first two pages, a step
    // every 5 pictures. The bytes go around.
    commands(&mut oled, &[0x26, 0, 0, 0, 1, 0, 0xff, 0x2f]);
    // 370 kHz for 64 rows of 1 + 15 + 50 ticks: 87.6 pictures a second.
    let first = oled.oled.next_event().unwrap() - oled.at;
    assert!((first.as_secs_f64() - 5.0 / 87.594).abs() < 1e-5);
    after(&mut oled, 1);
    assert_eq!(lit(&panel), [(0, 0), (127, 0), (0, 16)]);
    after(&mut oled, 10);
    assert_eq!(lit(&panel), [(9, 0), (10, 0), (0, 16)]);
    // Stopped, what moved stays where it went.
    commands(&mut oled, &[0x2e]);
    assert_eq!(oled.oled.next_event(), None);
    assert_eq!(lit(&panel), [(9, 0), (10, 0), (0, 16)]);
    // To the left, and up by a row in each step, all of the glass.
    commands(&mut oled, &[0xa3, 0, 64, 0x2a, 0, 0, 7, 1, 1, 0x2f]);
    let slower = oled.oled.next_event().unwrap() - oled.at;
    assert!((slower.as_secs_f64() - 2.0 / 87.594).abs() < 1e-5);
    after(&mut oled, 3);
    assert_eq!(lit(&panel), [(0, 13), (6, 61), (7, 61)]);
    commands(&mut oled, &[0x2e]);
    assert_eq!(lit(&panel), [(6, 0), (7, 0), (0, 16)]);
    // With four rows that stay, the others go around below them.
    commands(&mut oled, &[0xa3, 4, 60, 0x29, 0, 0, 7, 7, 2, 0x2f]);
    after(&mut oled, 7);
    assert_eq!(lit(&panel), [(13, 0), (14, 0), (7, 62)]);
}

#[test]
fn it_tells_whether_the_glass_is_off() {
    let (mut oled, _) = fed();
    assert_eq!(oled.give(), 0x40);
    commands(&mut oled, &[0xaf]);
    assert_eq!(oled.give(), 0x00);
}

#[test]
fn what_this_glass_cannot_do_stops_the_run() {
    let refused = |control: u8, bytes: &[u8]| {
        let (mut oled, _) = fed();
        let Err(EngineError::Unsupported(why)) = talk(&mut oled, control, bytes) else {
            panic!("{bytes:02x?} was taken");
        };
        why
    };
    assert!(refused(0x00, &[0x2f]).contains("before it was told how"));
    assert!(refused(0x00, &[0xa3, 1, 64]).contains("it has 64"));
    assert!(refused(0x00, &[0xa8, 0x1f]).contains("32 rows"));
    assert!(refused(0x00, &[0xda, 0x02]).contains("0xDA 0x12"));
    assert!(refused(0x00, &[0xd3, 0x08]).contains("8 rows"));
    assert!(refused(0x00, &[0xff]).contains("0xff"));
    // A byte that is no control byte, where one is waited for.
    let (mut oled, _) = fed();
    assert!(oled.start(false).unwrap());
    assert!(matches!(oled.send(0xae), Err(EngineError::Unsupported(_))));
}

/// The glass worked out a dot at a time, as the data sheet tells it.
struct Told {
    backwards: bool,
    inverse: bool,
    all_lit: bool,
    first: usize,
    still: usize,
    goes: usize,
    risen: usize,
}

impl Told {
    fn lights(&self, memory: &[[u8; 128]; 8], x: usize, y: usize) -> bool {
        let mut line = if self.backwards { y } else { 63 - y };
        if (self.still..self.still + self.goes).contains(&line) {
            line = self.still + (line - self.still + self.risen) % self.goes;
        }
        let row = (line + self.first) % 64;
        self.all_lit || (memory[row / 8][127 - x] >> (row % 8) & 1 == 1) != self.inverse
    }
}

#[test]
fn a_row_at_a_time_shows_what_a_dot_at_a_time_does() {
    let (mut oled, panel) = fed();
    commands(&mut oled, &[0x8d, 0x14, 0xaf, 0x20, 0x00]);
    // Noise, so that every place in it tells itself from the rest, written by
    // the segments as they are.
    let mut memory = [[0_u8; 128]; 8];
    let mut noise = 0x02f6_e2b1_u32;
    for byte in memory.iter_mut().flatten() {
        noise ^= noise << 13;
        noise ^= noise >> 17;
        noise ^= noise << 5;
        *byte = noise.to_le_bytes()[1];
    }
    commands(&mut oled, &[0xa0, 0x21, 0, 127, 0x22, 0, 7]);
    for page in &memory {
        talk(&mut oled, 0x40, page).unwrap();
    }
    for setting in 0..64_u8 {
        let area = [(0, 64), (16, 32), (0, 1), (8, 24)][usize::from(setting >> 2 & 3)];
        let up = setting % area.1;
        let told = Told {
            backwards: setting & 1 == 1,
            inverse: setting & 2 == 2,
            all_lit: setting % 16 == 15,
            first: usize::from(setting % 13 * 5),
            still: usize::from(area.0),
            goes: usize::from(area.1),
            risen: usize::from(up),
        };
        let say = |yes: bool, off: u8| off | u8::from(yes);
        commands(
            &mut oled,
            &[
                if told.backwards { 0xc8 } else { 0xc0 },
                say(told.inverse, 0xa6),
                say(told.all_lit, 0xa4),
                0x40 | (setting % 13 * 5),
                0xa3,
                area.0,
                area.1,
            ],
        );
        let mut seen = memory;
        if up > 0 {
            // It goes up by so many rows in one step, and its first page goes
            // sideways by a column.
            commands(&mut oled, &[0x29, 0, 0, 7, 0, up, 0x2f]);
            let due = oled.oled.next_event().unwrap() - oled.at;
            oled.wait(due).unwrap();
            seen[0].rotate_right(1);
        }
        for y in 0..64 {
            for x in 0..128 {
                let is_lit = told.lights(&seen, x, y);
                assert_eq!(panel.dot(x, y), is_lit, "{setting}: {x}, {y}");
            }
        }
        if up > 0 {
            commands(&mut oled, &[0x2e]);
            memory = seen;
        }
    }
}
