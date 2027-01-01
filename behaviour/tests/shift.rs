//! The shift register, pin by pin.

use behaviour::{Coded, ShiftRegister};
use protobench_conformance::{Scenario, check};
use protobench_contracts::{Drive, Engine, Input, Output, PinId, Span, Stop, Time, Volt};

fn ns(ns: u64) -> Time {
    Time::ZERO + Span::from_ns(ns)
}

/// A chip alone, and what each of its pins last did.
struct Alone {
    chip: Coded,
    drives: [Drive; 16],
}

impl Alone {
    /// Fed with 5 V, not being emptied, its outputs on.
    fn fed() -> Self {
        let mut alone = Self {
            chip: ShiftRegister::new(),
            drives: [Drive::HighZ; 16],
        };
        alone.set(0, ShiftRegister::VCC, 5.0);
        alone.set(0, ShiftRegister::MR, 5.0);
        alone
    }

    /// Runs up to `at`, and puts `volts` on a pin there.
    fn set(&mut self, at: u64, pin: PinId, volts: f64) {
        self.run(at);
        let voltage = Some(Volt(volts));
        self.chip
            .apply(ns(at), Input::Pin { pin, voltage })
            .unwrap();
    }

    fn run(&mut self, until: u64) {
        let mut out = Vec::new();
        while self.chip.advance(ns(until), &mut out).unwrap() == Stop::Output {
            for output in out.drain(..) {
                if let Output::Drive { pin, drive } = output {
                    self.drives[usize::from(pin.0)] = drive;
                }
            }
        }
    }

    /// A pulse 100 ns long on a pin, from `at`.
    fn pulse(&mut self, at: u64, pin: PinId) {
        self.set(at, pin, 5.0);
        self.set(at + 100, pin, 0.0);
    }

    /// Shifts a byte in from `at`, the highest bit first, a bit every 200 ns.
    fn shift(&mut self, at: u64, byte: u8) {
        for n in 0..8 {
            let at = at + 200 * n;
            let bit = byte >> (7 - n) & 1;
            self.set(at, ShiftRegister::DS, f64::from(bit) * 5.0);
            self.pulse(at + 50, ShiftRegister::SHCP);
        }
    }

    fn is_high(&self, pin: PinId) -> Option<bool> {
        match self.drives[usize::from(pin.0)] {
            Drive::Source { voltage, .. } => Some(voltage.0 > 2.5),
            Drive::HighZ => None,
        }
    }

    /// `Q7` to `Q0` as a number; `None` if any of them is let go.
    fn outputs(&self) -> Option<u8> {
        let bits = ShiftRegister::Q.into_iter().enumerate();
        bits.map(|(n, pin)| Some(u8::from(self.is_high(pin)?) << n))
            .sum()
    }
}

#[test]
fn what_is_shifted_in_comes_out_when_it_is_latched() {
    let mut chip = Alone::fed();
    chip.shift(1_000, 0xa6);
    chip.run(3_000);
    // Still what it held before: nothing.
    assert_eq!(chip.outputs(), Some(0x00));
    chip.set(3_000, ShiftRegister::STCP, 5.0);
    chip.run(3_000 + 19);
    assert_eq!(chip.outputs(), Some(0x00));
    chip.run(3_000 + 20);
    assert_eq!(chip.outputs(), Some(0xa6));
    // The first bit in is the one that ends on Q7.
    assert_eq!(chip.is_high(ShiftRegister::Q[7]), Some(true));
    assert_eq!(chip.is_high(ShiftRegister::Q[0]), Some(false));
}

#[test]
fn the_last_stage_comes_out_for_the_next_chip() {
    let mut chip = Alone::fed();
    chip.run(100);
    assert_eq!(chip.is_high(ShiftRegister::Q7S), Some(false));
    // A one, then seven zeros: it gets to the last stage with the eighth
    // tick.
    chip.shift(1_000, 0x80);
    assert_eq!(chip.is_high(ShiftRegister::Q7S), Some(true));
    // Nothing was latched: the outputs do not know.
    assert_eq!(chip.outputs(), Some(0x00));
    // One more tick and it is gone, 20 ns after the clock went up.
    chip.set(3_000, ShiftRegister::SHCP, 5.0);
    chip.run(3_000 + 19);
    assert_eq!(chip.is_high(ShiftRegister::Q7S), Some(true));
    chip.run(3_000 + 20);
    assert_eq!(chip.is_high(ShiftRegister::Q7S), Some(false));
}

#[test]
fn with_both_clocks_together_the_outputs_are_a_tick_behind() {
    let mut chip = Alone::fed();
    for (n, bit) in [1, 1, 0, 1].into_iter().enumerate() {
        let at = 1_000 + 200 * u64::try_from(n).unwrap();
        chip.set(at, ShiftRegister::DS, f64::from(bit) * 5.0);
        // The same instant on the two pins.
        chip.set(at + 50, ShiftRegister::SHCP, 5.0);
        chip.set(at + 50, ShiftRegister::STCP, 5.0);
        chip.set(at + 150, ShiftRegister::SHCP, 0.0);
        chip.set(at + 150, ShiftRegister::STCP, 0.0);
    }
    chip.run(3_000);
    // Four bits went in, 1101, and the outputs show the first three.
    assert_eq!(chip.outputs(), Some(0b110));
}

#[test]
fn mr_empties_the_stages_and_leaves_the_outputs() {
    let mut chip = Alone::fed();
    chip.shift(1_000, 0xff);
    chip.pulse(3_000, ShiftRegister::STCP);
    chip.set(4_000, ShiftRegister::MR, 0.0);
    chip.run(4_100);
    assert_eq!(chip.is_high(ShiftRegister::Q7S), Some(false));
    assert_eq!(chip.outputs(), Some(0xff));
    // While it is low the clock shifts nothing in.
    chip.set(4_200, ShiftRegister::DS, 5.0);
    chip.pulse(4_300, ShiftRegister::SHCP);
    chip.set(4_500, ShiftRegister::MR, 5.0);
    chip.pulse(5_000, ShiftRegister::STCP);
    chip.run(5_100);
    assert_eq!(chip.outputs(), Some(0x00));
}

#[test]
fn oe_lets_go_of_the_outputs_and_of_nothing_else() {
    let mut chip = Alone::fed();
    chip.shift(1_000, 0x81);
    chip.pulse(3_000, ShiftRegister::STCP);
    chip.set(4_000, ShiftRegister::OE, 5.0);
    chip.run(4_100);
    assert_eq!(chip.outputs(), None);
    assert_eq!(chip.is_high(ShiftRegister::Q7S), Some(true));
    // It goes on shifting and latching, unseen.
    chip.shift(5_000, 0x3c);
    chip.pulse(7_000, ShiftRegister::STCP);
    chip.set(8_000, ShiftRegister::OE, 0.0);
    chip.run(8_100);
    assert_eq!(chip.outputs(), Some(0x3c));
}

#[test]
fn without_power_it_holds_nothing() {
    let mut chip = Alone::fed();
    chip.shift(1_000, 0xff);
    chip.pulse(3_000, ShiftRegister::STCP);
    chip.set(4_000, ShiftRegister::VCC, 0.0);
    chip.run(4_100);
    assert_eq!(chip.outputs(), None);
    assert_eq!(chip.is_high(ShiftRegister::Q7S), None);
    chip.set(5_000, ShiftRegister::VCC, 5.0);
    chip.run(5_100);
    assert_eq!(chip.outputs(), Some(0x00));
}

#[test]
fn an_output_is_at_the_supply_or_at_ground_through_its_resistance() {
    let mut chip = Alone::fed();
    chip.set(10, ShiftRegister::VCC, 3.3);
    chip.set(20, ShiftRegister::MR, 3.3);
    chip.set(30, ShiftRegister::DS, 3.3);
    chip.set(100, ShiftRegister::SHCP, 3.3);
    chip.set(200, ShiftRegister::STCP, 3.3);
    chip.run(300);
    let source = |volts| Drive::Source {
        voltage: Volt(volts),
        resistance: ShiftRegister::OUTPUT,
    };
    assert_eq!(chip.drives[usize::from(ShiftRegister::Q[0].0)], source(3.3));
    assert_eq!(chip.drives[usize::from(ShiftRegister::Q[1].0)], source(0.0));
}

#[test]
fn the_shift_register_conforms() {
    let volts = |at, pin, volts| {
        let voltage = Some(Volt(volts));
        (ns(at), Input::Pin { pin, voltage })
    };
    let mut inputs = vec![
        volts(0, ShiftRegister::VCC, 5.0),
        volts(0, ShiftRegister::MR, 5.0),
    ];
    // Ones and zeros in, latched every three bits; emptied and let go on
    // the way.
    for n in 0..40 {
        let at = 1_000 + 317 * n;
        inputs.push(volts(at, ShiftRegister::DS, f64::from(n % 3 == 0) * 5.0));
        inputs.push(volts(at + 40, ShiftRegister::SHCP, 5.0));
        inputs.push(volts(at + 150, ShiftRegister::SHCP, 0.0));
        if n % 3 == 2 {
            inputs.push(volts(at + 160, ShiftRegister::STCP, 5.0));
            inputs.push(volts(at + 163, ShiftRegister::STCP, 0.0));
        }
        if n == 20 {
            inputs.push(volts(at + 200, ShiftRegister::MR, 0.0));
            inputs.push(volts(at + 210, ShiftRegister::OE, 5.0));
        }
        if n == 22 {
            inputs.push(volts(at + 200, ShiftRegister::MR, 5.0));
            inputs.push(volts(at + 210, ShiftRegister::OE, 0.0));
        }
    }
    let scenario = Scenario {
        length: Span::from_us(20),
        inputs,
    };
    check(|| Box::new(ShiftRegister::new()), &scenario).unwrap();
}
