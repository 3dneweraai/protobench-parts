//! The display with its own sixteen pins, pin by pin. What the chip does with
//! each byte is tried in `lcd`, which has the same one.

use behaviour::{BareLcd as Lcd, Coded, Screen};
use protobench_conformance::{Scenario, check};
use protobench_contracts::{
    Drive, Engine, EngineError, Input, Output, PinId, Span, Stop, Time, Volt,
};

const fn bus(line: u16) -> PinId {
    PinId(Lcd::D0.0 + line)
}

/// A display alone, with what each of its pins last did.
struct Alone {
    lcd: Coded,
    screen: Screen,
    drives: [Drive; 16],
    now: Time,
    /// What was put on its pins, and when.
    done: Vec<(Time, Input)>,
}

impl Alone {
    /// Fed with 5 V and started, its contrast at GND and ready to be written to.
    fn fed() -> Self {
        let mut alone = Self::turned_on(0.0);
        alone.wait(Span::from_ms(20));
        alone
    }

    /// Fed with 5 V this moment, as the bench is turned on, with E at so many
    /// volts before that.
    fn turned_on(enable: f64) -> Self {
        let screen = Screen::new();
        let mut alone = Self {
            lcd: Lcd::new(&screen),
            screen,
            drives: [Drive::HighZ; 16],
            now: Time::ZERO,
            done: Vec::new(),
        };
        for (pin, volts) in [
            (Lcd::VSS, 0.0),
            (Lcd::V0, 0.0),
            (Lcd::RS, 0.0),
            (Lcd::RW, 0.0),
            (Lcd::E, enable),
            (Lcd::VDD, 5.0),
        ] {
            alone.set(pin, volts).unwrap();
        }
        alone
    }

    fn set(&mut self, pin: PinId, volts: f64) -> Result<(), EngineError> {
        let voltage = Some(Volt(volts));
        let input = Input::Pin { pin, voltage };
        self.done.push((self.now, input));
        self.lcd.apply(self.now, input)?;
        self.wait(Span::from_ns(500));
        Ok(())
    }

    fn wait(&mut self, span: Span) {
        self.now = self.now + span;
        let mut out = Vec::new();
        loop {
            let stop = self.lcd.advance(self.now, &mut out).unwrap();
            for output in out.drain(..) {
                if let Output::Drive { pin, drive } = output {
                    self.drives[usize::from(pin.0)] = drive;
                }
            }
            if stop != Stop::Output {
                break;
            }
        }
    }

    /// Puts these on the lines of the bus from `first` on, and pulses E.
    fn pulse(&mut self, first: u16, bits: u8, is_data: bool) -> Result<(), EngineError> {
        self.set(Lcd::RS, if is_data { 5.0 } else { 0.0 })?;
        for line in first..8 {
            let is_high = bits >> (line - first) & 1 == 1;
            self.set(bus(line), if is_high { 5.0 } else { 0.0 })?;
        }
        self.set(Lcd::E, 5.0)?;
        self.set(Lcd::E, 0.0)
    }

    /// A byte by halves, as most wire it, and the time it takes.
    fn write(&mut self, byte: u8, is_data: bool) {
        self.pulse(4, byte >> 4, is_data).unwrap();
        self.pulse(4, byte & 0x0f, is_data).unwrap();
        self.wait(Span::from_us(if !is_data && byte < 4 { 2_000 } else { 50 }));
    }

    /// What the usual library does first, by four lines.
    fn begun() -> Self {
        let mut alone = Self::fed();
        for half in [3, 3, 3, 2] {
            alone.pulse(4, half, false).unwrap();
            alone.wait(Span::from_ms(5));
        }
        for byte in [0x28, 0x0c, 0x01, 0x06] {
            alone.write(byte, false);
        }
        alone
    }

    /// What it drives its bus with while E is high, `None` for a line it
    /// leaves alone, D0 first.
    fn read(&mut self, is_data: bool) -> [Option<bool>; 8] {
        self.set(Lcd::RS, if is_data { 5.0 } else { 0.0 }).unwrap();
        self.set(Lcd::RW, 5.0).unwrap();
        self.set(Lcd::E, 5.0).unwrap();
        let given = self.given();
        self.set(Lcd::E, 0.0).unwrap();
        self.wait(Span::from_us(50));
        given
    }

    fn given(&self) -> [Option<bool>; 8] {
        std::array::from_fn(|line| match self.drives[usize::from(Lcd::D0.0) + line] {
            Drive::Source { voltage, .. } => Some(voltage.0 > 2.5),
            Drive::HighZ => None,
        })
    }

    fn lines(&self) -> [String; 2] {
        self.screen.lines().map(|line| line.trim_end().to_owned())
    }
}

fn number(lines: &[Option<bool>]) -> Option<u8> {
    let bits = lines.iter().enumerate();
    bits.map(|(n, bit)| Some(u8::from((*bit)?) << n)).sum()
}

#[test]
fn it_shows_what_comes_by_four_lines_and_by_eight() {
    let mut four = Alone::begun();
    for byte in *b"Hello" {
        four.write(byte, true);
    }
    four.write(0xc0, false);
    four.write(b'1', true);
    assert_eq!(four.lines(), ["Hello", "1"]);

    let mut eight = Alone::fed();
    for (byte, is_data) in [(0x38, false), (0x0c, false), (b'H', true), (b'i', true)] {
        eight.pulse(0, byte, is_data).unwrap();
        eight.wait(Span::from_us(50));
    }
    assert_eq!(eight.lines(), ["Hi", ""]);
}

#[test]
fn it_has_started_when_the_program_of_its_board_does() {
    let mut lcd = Alone::turned_on(0.0);
    lcd.pulse(4, 0x3, false).unwrap();

    // Fed later than that, it takes its time.
    lcd.set(Lcd::VDD, 0.0).unwrap();
    lcd.wait(Span::from_ms(5));
    lcd.set(Lcd::VDD, 5.0).unwrap();
    lcd.wait(Span::from_ms(5));
    let wrong = lcd.pulse(4, 0x3, false).unwrap_err().to_string();
    assert!(wrong.contains("starting, which takes 10 ms"), "{wrong}");
}

#[test]
fn an_e_that_floated_high_as_power_came_is_no_write() {
    let mut lcd = Alone::turned_on(5.0);
    lcd.set(Lcd::E, 0.0).unwrap();
    lcd.wait(Span::from_ms(20));
    lcd.pulse(4, 0x3, false).unwrap();
}

#[test]
fn nothing_is_seen_until_the_contrast_is_turned_down() {
    let mut lcd = Alone::begun();
    lcd.write(b'A', true);
    lcd.set(Lcd::V0, 2.5).unwrap();
    assert_eq!(lcd.lines(), ["", ""]);
    // What is written meanwhile is there when it is.
    lcd.write(b'B', true);
    assert_eq!(lcd.lines(), ["", ""]);
    lcd.set(Lcd::V0, 1.0).unwrap();
    assert_eq!(lcd.lines(), ["AB", ""]);
}

#[test]
fn it_tells_who_reads_it_what_it_has() {
    let mut lcd = Alone::begun();
    lcd.write(b'K', true);
    assert_eq!(lcd.given(), [None; 8]);
    // The address, by halves: one letter was written. It is not busy.
    let [high, low] = [lcd.read(false), lcd.read(false)];
    assert_eq!([&high[..4], &low[..4]], [[None; 4]; 2]);
    assert_eq!([number(&high[4..]), number(&low[4..])], [Some(0), Some(1)]);
    assert_eq!(lcd.given(), [None; 8]);
    // And that letter.
    lcd.set(Lcd::RW, 0.0).unwrap();
    lcd.write(0x80, false);
    let [high, low] = [lcd.read(true), lcd.read(true)];
    let halves = [number(&high[4..]), number(&low[4..])];
    assert_eq!(halves, [Some(b'K' >> 4), Some(b'K' & 0x0f)]);
    // With RW high nothing is written.
    lcd.pulse(4, 0x4, true).unwrap();
    assert_eq!(lcd.lines(), ["K", ""]);

    // It says it is busy, by eight lines, while it clears.
    let mut lcd = Alone::fed();
    lcd.pulse(0, 0x38, false).unwrap();
    lcd.wait(Span::from_us(50));
    lcd.pulse(0, 0x01, false).unwrap();
    assert_eq!(number(&lcd.read(false)), Some(0x80));
    lcd.wait(Span::from_ms(2));
    assert_eq!(number(&lcd.read(false)), Some(0));
}

#[test]
fn a_byte_that_comes_too_soon_stops_the_run_and_says_why() {
    let mut lcd = Alone::begun();
    lcd.pulse(4, 0, false).unwrap();
    lcd.pulse(4, 1, false).unwrap();
    let wrong = lcd.pulse(4, 4, true).unwrap_err().to_string();
    assert!(wrong.contains("busy clearing"), "{wrong}");
}

#[test]
fn the_light_behind_it_is_lit_by_its_own_two_pins() {
    let mut lcd = Alone::begun();
    assert!(!lcd.screen.is_lit());
    lcd.set(Lcd::K, 0.0).unwrap();
    lcd.set(Lcd::A, 3.6).unwrap();
    assert!(lcd.screen.is_lit());
    lcd.set(Lcd::A, 0.4).unwrap();
    assert!(!lcd.screen.is_lit());
}

#[test]
fn it_passes_the_checks_of_an_engine() {
    let mut lcd = Alone::begun();
    lcd.write(0x0f, false);
    lcd.write(b'R', true);
    lcd.read(false);
    lcd.read(false);
    lcd.set(Lcd::V0, 3.0).unwrap();
    lcd.wait(Span::from_ms(500));
    lcd.set(Lcd::E, 5.0).unwrap();
    lcd.set(Lcd::VDD, 0.0).unwrap();
    let scenario = Scenario {
        length: lcd.now + Span::from_ms(1) - Time::ZERO,
        inputs: lcd.done,
    };
    check(|| Box::new(Lcd::new(&Screen::new())), &scenario).unwrap();
}
