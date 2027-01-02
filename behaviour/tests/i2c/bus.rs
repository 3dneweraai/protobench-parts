//! A part alone on an I²C bus, the master that talks to it, and the hand that
//! sets it while it runs.

use behaviour::{Coded, Dial, package};
use protobench_conformance::{Scenario, check};
use protobench_contracts::{
    Drive, Engine, EngineError, Input, Output, PinId, Span, Stop, Time, Volt,
};

use crate::wires::Script;

/// A quarter of a bit: what the master does takes next to no time.
const QUARTER: Span = Span::from_ns(250);

pub(crate) fn ms(ms: u64) -> Time {
    Time::ZERO + Span::from_ms(ms)
}

/// The leg of a part with this name.
pub(crate) fn leg(id: &str, name: &str) -> PinId {
    let at = package(id).legs.iter().position(|leg| leg.name == name);
    let at = at.unwrap_or_else(|| panic!("`{id}` has no leg {name}"));
    PinId(at.try_into().unwrap())
}

/// The leg that what feeds the part `id` is told from.
fn ground(id: &str) -> PinId {
    let fed = package(id).code.as_ref().unwrap().fed.as_ref().unwrap();
    PinId(fed.against.try_into().unwrap())
}

/// The two wires, the data first, and the address, as the part says.
fn wires(id: &str) -> ([PinId; 2], u8) {
    let on_bus = package(id).i2c.as_ref().unwrap();
    let pin = |leg: usize| PinId(leg.try_into().unwrap());
    ([on_bus.sda, on_bus.scl].map(pin), on_bus.address)
}

pub(crate) struct Desk {
    id: &'static str,
    pub(crate) part: Coded,
    hand: Vec<(&'static str, Dial)>,
    pub(crate) at: Time,
    address: u8,
    sda: PinId,
    scl: PinId,
    volts: f64,
    /// Whether each of the two holds SDA low.
    master: bool,
    device: bool,
    /// What the part did with its other legs, and when.
    pub(crate) did: Vec<(Time, PinId, Drive)>,
}

impl Desk {
    /// The part `id` set to `held`, fed from the start with so many volts at
    /// its leg `supply`.
    pub(crate) fn new(
        id: &'static str,
        supply: &str,
        volts: f64,
        held: &[(&'static str, f64)],
    ) -> Self {
        let hand: Vec<_> = held
            .iter()
            .map(|(name, at)| (*name, Dial::new(*at)))
            .collect();
        let ([sda, scl], address) = wires(id);
        let mut desk = Self {
            id,
            part: Coded::new(id, &hand),
            hand,
            at: Time::ZERO,
            address,
            sda,
            scl,
            volts,
            master: false,
            device: false,
            did: Vec::new(),
        };
        for pin in [sda, scl, leg(id, supply)] {
            desk.set(pin, volts).unwrap();
        }
        desk
    }

    /// Moves one of its settings.
    pub(crate) fn hand(&self, name: &str, to: f64) {
        let dial = self.hand.iter().find(|(known, _)| *known == name);
        dial.unwrap().1.set(to);
    }

    /// Puts a leg at so many volts.
    pub(crate) fn put(&mut self, name: &str, volts: f64) {
        self.set(leg(self.id, name), volts).unwrap();
    }

    fn set(&mut self, pin: PinId, volts: f64) -> Result<(), EngineError> {
        let voltage = Some(Volt(volts));
        self.part.apply(self.at, Input::Pin { pin, voltage })
    }

    fn sda(&mut self) -> Result<(), EngineError> {
        let is_low = self.master || self.device;
        self.set(self.sda, if is_low { 0.0 } else { self.volts })
    }

    /// Time passes, and what the part does to SDA is there at once.
    pub(crate) fn until(&mut self, to: Time) -> Result<(), EngineError> {
        loop {
            let mut out = Vec::new();
            let stop = self.part.advance(to.max(self.at), &mut out)?;
            self.at = self.part.now();
            for output in out {
                match output {
                    Output::Drive { pin, drive } if pin == self.sda => {
                        self.device = drive != Drive::HighZ;
                        self.sda()?;
                    }
                    Output::Drive { pin, drive } => self.did.push((self.at, pin, drive)),
                    _ => {}
                }
            }
            if stop == Stop::Deadline {
                return Ok(());
            }
        }
    }

    pub(crate) fn pass(&mut self, ms: u64) {
        self.until(self.at + Span::from_ms(ms)).unwrap();
    }

    fn wait(&mut self) -> Result<(), EngineError> {
        self.until(self.at + QUARTER)
    }

    /// One bit, which ends as the clock falls. Answers whether SDA was high.
    fn bit(&mut self, is_low: bool) -> Result<bool, EngineError> {
        // A chip moves SDA 300 ns after the clock fell.
        self.wait()?;
        self.master = is_low;
        self.sda()?;
        self.wait()?;
        self.set(self.scl, self.volts)?;
        self.wait()?;
        self.wait()?;
        let is_high = !(self.master || self.device);
        self.set(self.scl, 0.0)?;
        Ok(is_high)
    }

    fn begin(&mut self) -> Result<(), EngineError> {
        self.master = true;
        self.sda()?;
        self.wait()?;
        self.set(self.scl, 0.0)
    }

    fn end(&mut self) -> Result<(), EngineError> {
        self.bit(true)?;
        self.set(self.scl, self.volts)?;
        self.wait()?;
        self.master = false;
        self.sda()?;
        self.wait()
    }

    /// Whether it was taken.
    fn send(&mut self, byte: u8) -> Result<bool, EngineError> {
        for bit in (0..8).rev() {
            self.bit(byte >> bit & 1 == 0)?;
        }
        Ok(!self.bit(false)?)
    }

    /// Calls it, to read from it or to write, and answers whether it is there.
    pub(crate) fn is_there(&mut self, reads: bool) -> bool {
        self.begin().unwrap();
        let is_there = self.send(self.address << 1 | u8::from(reads)).unwrap();
        if is_there && reads {
            // One byte, and no more, or it would hold the wire.
            for _ in 0..8 {
                self.bit(false).unwrap();
            }
            self.bit(false).unwrap();
        }
        self.end().unwrap();
        is_there
    }

    /// Sends it these, and answers how the bench takes it.
    pub(crate) fn tries(&mut self, bytes: &[u8]) -> Result<(), EngineError> {
        self.begin()?;
        assert!(self.send(self.address << 1)?, "nobody is there");
        for byte in bytes {
            assert!(self.send(*byte)?, "{byte:#04x} is refused");
        }
        self.end()
    }

    pub(crate) fn write(&mut self, bytes: &[u8]) {
        self.tries(bytes).unwrap();
    }

    /// Reads so many, with no word of which.
    pub(crate) fn read<const N: usize>(&mut self) -> [u8; N] {
        self.begin().unwrap();
        assert!(self.send(self.address << 1 | 1).unwrap(), "nobody is there");
        let bytes = std::array::from_fn(|n| {
            let byte = (0..8).fold(0, |byte, _| byte << 1 | u8::from(self.bit(false).unwrap()));
            // Low is the master asking for another.
            self.bit(n + 1 < N).unwrap();
            byte
        });
        self.end().unwrap();
        bytes
    }

    /// Reads from a register on.
    pub(crate) fn from<const N: usize>(&mut self, register: u8) -> [u8; N] {
        self.write(&[register]);
        self.read()
    }

    /// How many times it says that it was read.
    pub(crate) fn answered(&self) -> u32 {
        self.part.works().asked().unwrap().answered()
    }

    /// Keeps how it is, does something, goes back, and does it again: it has
    /// to say the same.
    pub(crate) fn twice<T: PartialEq + std::fmt::Debug>(
        &mut self,
        mut does: impl FnMut(&mut Self) -> T,
    ) {
        let (mut kept, at) = (Vec::new(), self.at);
        self.part.snapshot(&mut kept).unwrap();
        let once = does(self);
        self.part.rewind(&mut &kept[..]).unwrap();
        self.at = at;
        assert_eq!(does(self), once);
    }
}

/// Checks that the part `id` is an engine like any other as a master says what
/// is in `script` to it, with its power cut for 10 ms at `cut`.
pub(crate) fn conforms(
    id: &str,
    supply: &str,
    held: &[(&'static str, f64)],
    script: &Script,
    cut: Time,
) {
    let ([sda, scl], _) = wires(id);
    let us = |us| Time::ZERO + Span::from_us(us);
    let volts = |pin, at, volts| {
        let voltage = Some(Volt(volts));
        (at, Input::Pin { pin, voltage })
    };
    let (vcc, gnd) = (leg(id, supply), ground(id));
    let mut inputs = vec![
        volts(gnd, us(5), 0.0),
        volts(vcc, us(10), 5.0),
        volts(sda, us(20), 5.0),
        volts(scl, us(20), 5.0),
        volts(vcc, cut, 0.0),
        volts(vcc, cut + Span::from_ms(10), 5.0),
    ];
    inputs.extend(script.inputs(sda, scl));
    inputs.sort_by_key(|(at, _)| *at);
    let scenario = Scenario {
        length: script.at - Time::ZERO,
        inputs,
    };
    let make = || {
        let dials: Vec<_> = held
            .iter()
            .map(|(name, at)| (*name, Dial::new(*at)))
            .collect();
        Box::new(Coded::new(id, &dials)) as Box<_>
    };
    check(make, &scenario).unwrap();
}
