//! An MCP4725 on its small board: a voltage that a number of 12 bits says,
//! from 0 to what it is fed with.
//!
//! It keeps a number for when it is turned on, which takes it 25 ms to write:
//! meanwhile it hears no other.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

const GND: Leg = Leg(0);
const VCC: Leg = Leg(1);
const OUT: Leg = Leg(5);
/// What its output is like, in ohms, while it gives a voltage.
const GIVES: f64 = 1.0;
/// What holds its output to the ground while it rests.
const RESTS: [f64; 3] = [1_000.0, 100_000.0, 500_000.0];
/// How little its supply moves for it to matter: less than a step of it.
const STEP: f64 = 0.001;
/// How long it takes to write what it keeps.
const WRITES: Span = Span::from_ms(25);

/// A number of 12 bits, and how it rests, if it does: from 1, by [`RESTS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Said {
    code: u16,
    rests: u8,
}

/// The converter.
#[derive(Debug)]
pub struct Mcp4725 {
    now: Said,
    kept: Said,
    /// When what it keeps is written, while it writes.
    written: Option<Time>,
    told: [u8; 3],
    count: usize,
    says: [u8; 5],
    asked: Asked,
}

impl Mcp4725 {
    /// Gives what it was told, by what it is fed with.
    fn drive(&self, bench: &mut Bench) {
        let supply = bench.volts(VCC);
        bench.leaves(0, supply - STEP, supply + STEP);
        match self.now.rests {
            0 => {
                let volts = supply * f64::from(self.now.code) / 4_096.0;
                bench.pull_above(OUT, GND, volts, GIVES);
            }
            rests => bench.pull(OUT, GND, RESTS[usize::from(rests) - 1]),
        }
    }

    /// Two bytes, or three, are an order; and after them comes another.
    fn told(&mut self, bench: &mut Bench, at: Time) {
        let [first, second, third] = self.told;
        let (said, keeps) = match (first >> 5, self.count) {
            (0 | 1, 2) => {
                let code = u16::from_be_bytes([first & 0x0f, second]);
                let rests = first >> 4 & 3;
                (Said { code, rests }, false)
            }
            (order @ 2..=3, 3) => {
                let code = u16::from_be_bytes([second, third]) >> 4;
                let rests = first >> 1 & 3;
                (Said { code, rests }, order == 3)
            }
            (_, 3) => return self.count = 0,
            _ => return,
        };
        self.count = 0;
        if self.written.is_some() {
            return;
        }
        self.now = said;
        if keeps {
            (self.kept, self.written) = (said, Some(at + WRITES));
            bench.wake_at(at + WRITES);
        }
        self.drive(bench);
    }
}

impl Part for Mcp4725 {
    fn new(_: &mut Bench) -> Self {
        // As it comes from the factory: half of it.
        let half = Said {
            code: 0x800,
            rests: 0,
        };
        Self {
            now: half,
            kept: half,
            written: None,
            told: [0; 3],
            count: 0,
            says: [0; 5],
            asked: Asked::default(),
        }
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, is_fed: bool) {
        (self.now, self.written, self.count) = (self.kept, None, 0);
        bench.sleep();
        if is_fed {
            self.drive(bench);
        } else {
            bench.let_go(OUT);
        }
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        self.count = 0;
        if reads {
            let Said { code, rests } = self.now;
            let [high, low] = (code << 4).to_be_bytes();
            let idle = if self.written.is_some() { 0 } else { 0x80 };
            let [kept_high, kept_low] = self.kept.code.to_be_bytes();
            let how = idle | 0x40 | rests << 1;
            self.says = [how, high, low, self.kept.rests << 5 | kept_high, kept_low];
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        self.told[self.count] = byte;
        self.count += 1;
        self.told(bench, at);
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        let byte = self.says[self.count % 5];
        self.count += 1;
        byte
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        // Its supply moved, or what it keeps is written.
        self.written = self.written.filter(|written| at < *written);
        if let Some(written) = self.written {
            bench.wake_at(written);
        }
        self.drive(bench);
    }
}

part!(Mcp4725);
