//! A master on an I²C bus that does what it was told beforehand, for the
//! tests of what hangs on the bus.

// Each test file uses a part of it.
#![allow(dead_code)]

use protobench_contracts::{
    Descriptor, Drive, Engine, EngineError, Fidelity, Input, Ohm, Output, PinId, PinInfo, Span,
    Stop, Time, Volt,
};

/// A quarter of a period of the clock, which runs at 100 kHz.
pub(crate) const QUARTER: u64 = 2_500_000;

/// So many quarters.
pub(crate) fn quarters(count: u64) -> Span {
    Span::from_ps(count * QUARTER)
}

/// What the master does to the two wires, and when it looks at SDA.
#[derive(Debug, Clone, Default)]
pub(crate) struct Script {
    /// Where it is: the clock fell here, or the bus is free.
    pub(crate) at: Time,
    /// When it pulls a wire low or lets it go: SDA is 0, SCL is 1.
    pub(crate) moves: Vec<(Time, usize, bool)>,
    /// When it reads SDA, in the middle of each clock.
    pub(crate) looks: Vec<Time>,
}

impl Script {
    pub(crate) fn wait(&mut self, span: Span) {
        self.at = self.at + span;
    }

    /// Pulls a wire low or lets it go, so many quarters from here.
    fn pull(&mut self, after: u64, wire: usize, low: bool) {
        self.moves.push((self.at + quarters(after), wire, low));
    }

    pub(crate) fn start(&mut self) {
        self.pull(0, 0, true);
        self.pull(2, 1, true);
        self.wait(quarters(2));
    }

    /// A START with no STOP before it.
    pub(crate) fn again(&mut self) {
        self.pull(1, 0, false);
        self.pull(2, 1, false);
        self.wait(quarters(4));
        self.start();
    }

    pub(crate) fn stop(&mut self) {
        self.pull(1, 0, true);
        self.pull(2, 1, false);
        self.pull(4, 0, false);
        self.wait(quarters(6));
    }

    /// One clock, with SDA held low or let go.
    pub(crate) fn bit(&mut self, low: bool) {
        self.pull(1, 0, low);
        self.pull(2, 1, false);
        self.looks.push(self.at + quarters(3));
        self.pull(4, 1, true);
        self.wait(quarters(4));
    }

    /// Eight bits, and a ninth for the answer.
    pub(crate) fn send(&mut self, byte: u8) {
        for bit in (0..8).rev() {
            self.bit(byte >> bit & 1 == 0);
        }
        self.bit(false);
    }

    /// Eight bits from the device, and whether the master wants more.
    pub(crate) fn receive(&mut self, more: bool) {
        for _ in 0..8 {
            self.bit(false);
        }
        self.bit(more);
    }

    /// A whole write to the device at `address`.
    pub(crate) fn write(&mut self, address: u8, bytes: &[u8]) {
        self.start();
        self.send(address << 1);
        for byte in bytes {
            self.send(*byte);
        }
        self.stop();
    }

    /// A whole read of `count` bytes.
    pub(crate) fn read(&mut self, address: u8, count: usize) {
        self.start();
        self.send(address << 1 | 1);
        for left in (0..count).rev() {
            self.receive(left > 0);
        }
        self.stop();
    }

    /// The same, as what a pin of a device alone would be told: `sda` and
    /// `scl` are its pins.
    pub(crate) fn inputs(&self, sda: PinId, scl: PinId) -> Vec<(Time, Input)> {
        let mut moves = self.moves.clone();
        moves.sort_by_key(|(at, ..)| *at);
        let input = |(at, wire, low): (Time, usize, bool)| {
            let pin = [sda, scl][wire];
            let voltage = Some(Volt(if low { 0.0 } else { 5.0 }));
            (at, Input::Pin { pin, voltage })
        };
        moves.into_iter().map(input).collect()
    }
}

/// The bytes that went over the bus, each with whether it was answered,
/// from SDA at each look.
pub(crate) fn bytes(levels: &[bool]) -> Vec<(u8, bool)> {
    let byte = |nine: &[bool; 9]| {
        let value = nine[..8]
            .iter()
            .fold(0, |byte, bit| byte << 1 | u8::from(*bit));
        (value, !nine[8])
    };
    levels.as_chunks().0.iter().map(byte).collect()
}

/// The master of a [`Script`]: open drain on both wires.
#[derive(Debug)]
pub(crate) struct Master {
    descriptor: Descriptor,
    moves: Vec<(Time, usize, bool)>,
    done: usize,
    now: Time,
}

impl Master {
    pub(crate) const SDA: PinId = PinId(0);
    pub(crate) const SCL: PinId = PinId(1);

    pub(crate) fn new(script: &Script) -> Self {
        let mut moves = script.moves.clone();
        moves.sort_by_key(|(at, ..)| *at);
        let pin = |name: &str| PinInfo { name: name.into() };
        Self {
            descriptor: Descriptor {
                name: "master".into(),
                fidelity: Fidelity::Behaviour,
                capabilities: Vec::new(),
                pins: vec![pin("SDA"), pin("SCL")],
            },
            moves,
            done: 0,
            now: Time::ZERO,
        }
    }
}

impl Engine for Master {
    fn descriptor(&self) -> &Descriptor {
        &self.descriptor
    }

    fn now(&self) -> Time {
        self.now
    }

    fn next_event(&self) -> Option<Time> {
        self.moves.get(self.done).map(|(at, ..)| *at)
    }

    fn advance(&mut self, deadline: Time, out: &mut Vec<Output>) -> Result<Stop, EngineError> {
        let Some(&(at, wire, low)) = self.moves.get(self.done).filter(|m| m.0 <= deadline) else {
            self.now = deadline;
            return Ok(Stop::Deadline);
        };
        (self.now, self.done) = (at, self.done + 1);
        let drive = if low {
            Drive::Source {
                voltage: Volt(0.0),
                resistance: Ohm(25.0),
            }
        } else {
            Drive::HighZ
        };
        out.push(Output::Drive {
            pin: [Self::SDA, Self::SCL][wire],
            drive,
        });
        Ok(Stop::Output)
    }

    fn apply(&mut self, at: Time, _: Input) -> Result<(), EngineError> {
        self.now = at;
        Ok(())
    }

    fn reset(&mut self) {
        (self.done, self.now) = (0, Time::ZERO);
    }
}
