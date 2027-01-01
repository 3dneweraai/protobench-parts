//! What the logic chips do alike: each says where its outputs go by where its
//! inputs are, and by what it holds, if it holds anything.

use std::fmt::Debug;

use protobench_part::{Bench, Leg, Part, Time};

/// How an output is taken up and down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
    /// So many volts less than the supply.
    pub less: f64,
    /// By so many ohms, up and down.
    pub up: f64,
    /// Down, to ground.
    pub down: f64,
}

/// Of the chips of 74HC: some 0.2 V are lost giving or taking 6 mA.
#[must_use]
pub fn hc(_: f64) -> Output {
    Output {
        less: 0.0,
        up: 30.0,
        down: 30.0,
    }
}

/// Of those of CD4000, which give little, and more with more volts: about 1 mA
/// at 5 V loses 0.4 V.
#[must_use]
pub fn cd(volts: f64) -> Output {
    let ohms = 2_000.0 / volts.max(1.0);
    Output {
        less: 0.0,
        up: ohms,
        down: ohms,
    }
}

/// A logic chip.
pub trait Chip: Debug {
    /// Its supply.
    const VCC: Leg;
    /// And its ground.
    const GND: Leg;
    /// The legs that push, the first told by bit 0.
    const OUTPUTS: &'static [Leg];

    /// As it is when power comes.
    fn fresh(bench: &Bench) -> Self;

    /// One of its inputs moved. One that holds nothing has nothing to do here.
    fn heard(&mut self, _: &Bench) {}

    /// Which of its outputs are high, a bit for each.
    fn says(&self, bench: &Bench) -> u32;

    /// How its outputs are, with so many volts on it.
    #[must_use]
    fn output(volts: f64) -> Output {
        hc(volts)
    }
}

/// A chip, on the bench.
#[derive(Debug)]
pub struct Logic<C>(C);

impl<C: Chip> Logic<C> {
    fn show(&self, bench: &mut Bench) {
        let says = self.0.says(bench);
        let Output { less, up, down } = C::output(bench.volts(C::VCC) - bench.volts(C::GND));
        for (n, leg) in C::OUTPUTS.iter().enumerate() {
            if says >> n & 1 == 1 {
                bench.pull_above(*leg, C::VCC, -less, up);
            } else {
                bench.pull(*leg, C::GND, down);
            }
        }
    }
}

impl<C: Chip> Part for Logic<C> {
    fn new(bench: &mut Bench) -> Self {
        Self(C::fresh(bench))
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, _: bool) {
        self.0 = C::fresh(bench);
        self.0.heard(bench);
        self.show(bench);
    }

    fn heard(&mut self, bench: &mut Bench, _: Time) {
        self.0.heard(bench);
        self.show(bench);
    }
}

/// What gates that are all alike say: each by its inputs, in the order of the
/// outputs.
pub fn gates<const N: usize>(
    bench: &Bench,
    inputs: &[[usize; N]],
    is_high: impl Fn([bool; N]) -> bool,
) -> u32 {
    let all = inputs.iter().enumerate().map(|(n, legs)| {
        let at = legs.map(|leg| bench.is_high(Leg(leg)));
        u32::from(is_high(at)) << n
    });
    all.sum()
}

/// The number on some legs, the first of them its lowest bit.
#[must_use]
pub fn number(bench: &Bench, legs: &[usize]) -> u8 {
    let bits = legs.iter().rev();
    bits.fold(0, |number, leg| {
        number << 1 | u8::from(bench.is_high(Leg(*leg)))
    })
}
