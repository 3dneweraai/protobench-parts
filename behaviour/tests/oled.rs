//! The display of dots on a bench, with a master that talks to it as the
//! usual libraries do.

mod wires;

use behaviour::{Oled, Panel};
use protobench_contracts::{Ohm, Span, Time, Volt};
use protobench_core::{Bench, BenchError, NetId};
use protobench_parts::Load;
use wires::{Master, Script, bytes};

/// After the address: what follows is commands, or the picture.
const COMMANDS: u8 = 0x00;
const PICTURE: u8 = 0x40;

/// A display, a master and the two pull-ups.
struct Desk {
    bench: Bench,
    sda: NetId,
    panel: Panel,
    looks: Vec<Time>,
}

impl Desk {
    fn new(script: &Script) -> Self {
        Self::fed_with(script, 5.0)
    }

    fn fed_with(script: &Script, volts: f64) -> Self {
        let mut bench = Bench::new();
        let panel = Panel::new();
        let oled = bench.add(Oled::new(&panel));
        let master = bench.add(Master::new(script));
        let [ground, supply, sda, scl] = ["GND", "5V", "SDA", "SCL"].map(|name| bench.net(name));
        for (net, pin) in [
            (ground, Oled::GND),
            (supply, Oled::VCC),
            (sda, Oled::SDA),
            (scl, Oled::SCL),
        ] {
            bench.connect(net, oled, pin).unwrap();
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
            panel,
            looks: script.looks.clone(),
        }
    }

    /// Runs the whole script: the bytes that went over the bus, each with
    /// whether it was answered.
    fn run(&mut self) -> Result<Vec<(u8, bool)>, BenchError> {
        let mut levels = Vec::new();
        for at in self.looks.clone() {
            self.bench.run_until(at)?;
            levels.push(self.bench.voltage(self.sda).unwrap().0 > 2.5);
        }
        self.bench.run_until(self.bench.now() + Span::from_ms(1))?;
        Ok(bytes(&levels))
    }
}

fn commands(script: &mut Script, list: &[u8]) {
    let mut all = vec![COMMANDS];
    all.extend(list);
    script.write(Oled::ADDRESS, &all);
}

fn picture(script: &mut Script, dots: &[u8]) {
    let mut all = vec![PICTURE];
    all.extend(dots);
    script.write(Oled::ADDRESS, &all);
}

/// What the most used library sends first, for a module of 128 by 64 fed by
/// its own pump; then it is wiped, which the library does by sending its own
/// picture, all dark.
fn begun() -> Script {
    let mut script = Script::default();
    script.wait(Span::from_ms(1));
    let start = [
        0xae, 0xd5, 0x80, 0xa8, 0x3f, 0xd3, 0x00, 0x40, 0x8d, 0x14, 0x20, 0x00, 0xa1, 0xc8, 0xda,
        0x12, 0x81, 0xcf, 0xd9, 0xf1, 0xdb, 0x40, 0xa4, 0xa6, 0x2e, 0xaf,
    ];
    commands(&mut script, &start);
    commands(&mut script, &[0x22, 0x00, 0xff, 0x21, 0x00, 0x7f]);
    for _ in 0..64 {
        picture(&mut script, &[0; 16]);
    }
    script
}

#[test]
fn it_answers_to_its_address_and_to_no_other() {
    let mut script = Script::default();
    script.wait(Span::from_ms(1));
    script.write(Oled::ADDRESS, &[COMMANDS, 0xae]);
    script.write(Oled::ADDRESS + 1, &[COMMANDS, 0xae]);
    let mut desk = Desk::new(&script);
    let went = desk.run().unwrap();
    let expected = [
        (0x78, true),
        (0x00, true),
        (0xae, true),
        (0x7a, false),
        (0x00, false),
        (0xae, false),
    ];
    assert_eq!(went, expected);
}

#[test]
fn it_shows_what_a_library_draws_after_its_start() {
    let mut script = begun();
    // A square of four by four, eight columns in and on the second band.
    commands(&mut script, &[0x22, 0x01, 0x01, 0x21, 0x08, 0x0b]);
    picture(&mut script, &[0x0f; 4]);
    let mut desk = Desk::new(&script);
    let went = desk.run().unwrap();
    assert!(went.iter().all(|(_, answered)| *answered));
    assert!(desk.panel.is_on());
    assert_eq!(desk.panel.count(), 16);
    assert_eq!(desk.panel.bounds(), Some([8, 8, 11, 11]));
    assert_eq!(desk.panel.drawn(), ["####"; 4]);
    // As bright as it was told to be: 0xCF of 0xFF.
    assert!((desk.panel.brightness() - 208.0 / 256.0).abs() < 1e-6);
}

#[test]
fn before_it_is_wiped_it_shows_what_its_memory_came_with() {
    let mut script = Script::default();
    script.wait(Span::from_ms(1));
    commands(&mut script, &[0x8d, 0x14, 0xaf]);
    let mut desk = Desk::new(&script);
    desk.run().unwrap();
    let lit = desk.panel.count();
    assert!((3_000..5_200).contains(&lit), "{lit}");
}

#[test]
fn it_tells_a_master_that_reads_it_whether_it_is_off() {
    let mut script = Script::default();
    script.wait(Span::from_ms(1));
    script.read(Oled::ADDRESS, 1);
    commands(&mut script, &[0x8d, 0x14, 0xaf]);
    script.read(Oled::ADDRESS, 1);
    let mut desk = Desk::new(&script);
    let went = desk.run().unwrap();
    assert_eq!(went[1].0 & 0x40, 0x40, "{went:x?}");
    assert_eq!(went.last().unwrap().0 & 0x40, 0, "{went:x?}");
}

#[test]
fn with_nothing_to_feed_it_it_is_not_there() {
    let mut desk = Desk::fed_with(&begun(), 0.0);
    let went = desk.run().unwrap();
    assert!(went.iter().all(|(_, answered)| !*answered));
    assert!(!desk.panel.is_on());
    assert_eq!(desk.panel.count(), 0);
}

#[test]
fn what_it_does_not_do_stops_the_bench_and_says_what() {
    let mut script = begun();
    // Scrolling by itself, started.
    commands(&mut script, &[0x2f]);
    let mut desk = Desk::new(&script);
    let error = desk.run().unwrap_err().to_string();
    assert!(error.contains("scroll"), "{error}");

    // A module of 32 rows is another glass.
    let mut script = Script::default();
    script.wait(Span::from_ms(1));
    commands(&mut script, &[0xa8, 0x1f]);
    let mut desk = Desk::new(&script);
    let error = desk.run().unwrap_err().to_string();
    assert!(error.contains("32 rows"), "{error}");
}
