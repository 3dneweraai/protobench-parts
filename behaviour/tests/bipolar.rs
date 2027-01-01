//! A motor of two coils and its driver, wired to each other on a bench.

use behaviour::{BipolarStepper, Coded, Dial, StepDriver};
use protobench_contracts::{
    Descriptor, Drive, Element, Engine, EngineError, Fidelity, Input, NodeId, Ohm, Output, PinId,
    PinInfo, Span, Stop, Time, Volt,
};
use protobench_core::{Bench, EngineId, NetId};
use protobench_parts::Load;

/// The pins of the driver a hand has, in the order it has them.
const HELD: [PinId; 6] = [
    StepDriver::STEP,
    StepDriver::DIR,
    StepDriver::MS[0],
    StepDriver::MS[1],
    StepDriver::MS[2],
    StepDriver::ENABLE,
];
const STEP: u16 = 0;
const DIR: u16 = 1;
const ENABLE: u16 = 5;

/// A hand that puts its pins high and low when it was told to.
#[derive(Debug)]
struct Hand {
    descriptor: Descriptor,
    /// What is left to do: when, which pin, and whether it goes high.
    todo: std::collections::VecDeque<(Time, u16, bool)>,
    now: Time,
}

impl Engine for Hand {
    fn descriptor(&self) -> &Descriptor {
        &self.descriptor
    }

    fn now(&self) -> Time {
        self.now
    }

    fn next_event(&self) -> Option<Time> {
        self.todo.front().map(|(at, ..)| *at)
    }

    fn advance(&mut self, deadline: Time, out: &mut Vec<Output>) -> Result<Stop, EngineError> {
        let is_due = |(at, ..): &(Time, u16, bool)| *at <= deadline;
        let Some((at, pin, is_high)) = self.todo.front().copied().filter(is_due) else {
            self.now = deadline;
            return Ok(Stop::Deadline);
        };
        self.todo.pop_front();
        self.now = at;
        out.push(Output::Drive {
            pin: PinId(pin),
            drive: Drive::Source {
                voltage: Volt(if is_high { 5.0 } else { 0.0 }),
                resistance: Ohm(25.0),
            },
        });
        Ok(Stop::Output)
    }

    fn apply(&mut self, at: Time, _: Input) -> Result<(), EngineError> {
        self.now = at;
        Ok(())
    }

    fn reset(&mut self) {
        self.todo.clear();
        self.now = Time::ZERO;
    }
}

struct Table {
    bench: Bench,
    hand: EngineId,
    driver: EngineId,
    motor: EngineId,
    /// Where each coil is, from which end to which.
    coils: [[NetId; 2]; 2],
    limit: Dial,
    at: Time,
}

impl Table {
    /// A motor on a driver fed with so many volts, its screw at 1 A.
    fn new(volts: f64) -> Self {
        let mut bench = Bench::new();
        let limit = Dial::new(1.0);
        let pins = HELD.map(|pin| PinInfo {
            name: format!("{pin:?}"),
        });
        let hand = bench.add(Hand {
            descriptor: Descriptor {
                name: "hand".into(),
                fidelity: Fidelity::Behaviour,
                capabilities: Vec::new(),
                pins: pins.into(),
            },
            todo: std::collections::VecDeque::new(),
            now: Time::ZERO,
        });
        let driver = bench.add(StepDriver::new(limit.clone()));
        let motor = bench.add(BipolarStepper::new());
        for (n, pin) in (0..).zip(HELD) {
            let net = bench.net(format!("held {n}"));
            bench.connect(net, hand, PinId(n)).unwrap();
            bench.connect(net, driver, pin).unwrap();
        }
        // RESET is wired to SLEEP, which the board holds high.
        for (volts, pins) in [
            (0.0, &[StepDriver::GND][..]),
            (
                5.0,
                &[StepDriver::VDD, StepDriver::SLEEP, StepDriver::RESET],
            ),
            (volts, &[StepDriver::VMOT]),
        ] {
            let net = bench.net(format!("{volts} V"));
            let supply = bench.add(Load::new(Volt(volts), Ohm(0.05)));
            bench.connect(net, supply, Load::PIN).unwrap();
            for pin in pins {
                bench.connect(net, driver, *pin).unwrap();
            }
        }
        let coils = [
            (StepDriver::COIL_1, BipolarStepper::A),
            (StepDriver::COIL_2, BipolarStepper::B),
        ];
        let coils = coils.map(|(from, to)| {
            let nets = [0, 1].map(|n| {
                let net = bench.net(format!("{:?}", to[n]));
                bench.connect(net, driver, from[n]).unwrap();
                bench.connect(net, motor, to[n]).unwrap();
                net
            });
            let coil = Element::Resistor {
                a: NodeId(0),
                b: NodeId(0),
                resistance: Ohm(BipolarStepper::COIL),
            };
            bench.part(coil, nets[0], nets[1]).unwrap();
            nets
        });
        let at = Time::ZERO;
        let mut table = Self {
            bench,
            hand,
            driver,
            motor,
            coils,
            limit,
            at,
        };
        table.wait(50);
        table
    }

    fn wait(&mut self, ms: u64) {
        self.at = self.at + Span::from_ms(ms);
        self.bench.run_until(self.at).unwrap();
    }

    fn set(&mut self, pin: u16, is_high: bool) {
        let at = self.at;
        let hand = self.bench.engine_mut::<Hand>(self.hand).unwrap();
        hand.todo.push_back((at, pin, is_high));
        self.wait(1);
    }

    /// So many steps, each high for a while and then low until the next, and
    /// a rest. Answers how many whole steps the motor took.
    fn walk(&mut self, count: usize, high: Span, every: impl Fn(usize) -> f64) -> f64 {
        let from = self.steps();
        let mut at = self.at;
        let hand = self.bench.engine_mut::<Hand>(self.hand).unwrap();
        for n in 0..count {
            hand.todo.push_back((at, STEP, true));
            hand.todo.push_back((at + high, STEP, false));
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let next = Span::from_ns((every(n) * 1e9) as u64);
            at = at + next;
        }
        self.bench.run_until(at).unwrap();
        self.at = at;
        self.wait(100);
        self.steps() - from
    }

    fn motor(&self) -> &Coded {
        self.bench.engine(self.motor).unwrap()
    }

    fn degrees(&self) -> f64 {
        self.motor().works().moves().angle
    }

    fn steps(&self) -> f64 {
        self.degrees() / 360.0 * BipolarStepper::STEPS
    }

    fn lost(&self) -> f64 {
        self.motor().works().steps().unwrap().lost
    }

    /// The current in each coil.
    fn amperes(&self) -> [f64; 2] {
        let volts = |net| self.bench.voltage(net).map_or(0.0, |volts| volts.0);
        let across = self.coils.map(|[from, to]| volts(from) - volts(to));
        across.map(|volts| volts / BipolarStepper::COIL)
    }

    /// Whether the driver holds the motor.
    fn is_on(&self) -> bool {
        let driver: &Coded = self.bench.engine(self.driver).unwrap();
        let coils = StepDriver::COIL_1.into_iter().chain(StepDriver::COIL_2);
        let on = coils.filter(|leg| driver.drives(*leg) != Drive::HighZ);
        match on.count() {
            0 => false,
            4 => true,
            some => panic!("it holds {some} ends of its coils"),
        }
    }

    /// What the driver is to the supply of the motor, in ohms.
    fn resists(&mut self, volts: f64) -> f64 {
        let driver: &mut Coded = self.bench.engine_mut(self.driver).unwrap();
        driver.resists(volts).unwrap()
    }
}

const SHORT: Span = Span::from_us(2);

fn is_near(a: f64, b: f64, by: f64) -> bool {
    (a - b).abs() < by
}

#[test]
fn a_turn_is_two_hundred_steps_and_back_again_the_other_way() {
    let mut table = Table::new(12.0);
    table.set(DIR, true);
    let took = table.walk(200, SHORT, |_| 1.0 / 500.0);
    assert!(is_near(took, 200.0, 0.1), "{took}");
    table.set(DIR, false);
    let took = table.walk(50, SHORT, |_| 1.0 / 500.0);
    assert!(is_near(took, -50.0, 0.1), "{took}");
    let turned = table.degrees();
    assert!(is_near(turned, 270.0, 1.0), "{turned}");
    assert!(table.lost().abs() < 0.1);
}

/// What its three little pins are for.
#[test]
fn its_steps_are_as_small_as_it_is_told() {
    for (ms, parts) in [
        ([true, false, false], 2_u8),
        ([false, true, false], 4),
        ([true, true, false], 8),
        ([true, true, true], 16),
    ] {
        let mut table = Table::new(12.0);
        table.set(DIR, true);
        for (pin, is_high) in (2..).zip(ms) {
            table.set(pin, is_high);
        }
        let took = table.walk(usize::from(parts) * 10, SHORT, |_| {
            1.0 / (400.0 * f64::from(parts))
        });
        assert!(is_near(took, 10.0, 0.1), "{parts}: {took}");
    }
}

/// Seven tenths of what the screw says in each of the two, for whole steps:
/// the coils would take 4 A of the 12 V if nobody held them back.
#[test]
fn its_screw_says_the_current_whatever_feeds_it() {
    for volts in [9.0, 12.0, 24.0] {
        let mut table = Table::new(volts);
        let half = std::f64::consts::FRAC_1_SQRT_2;
        let [a, b] = table.amperes();
        assert!(is_near(a, half, 0.01) && is_near(b, half, 0.01), "{a} {b}");
        table.limit.set(1.5);
        table.walk(1, SHORT, |_| 0.1);
        let [a, b] = table.amperes().map(f64::abs);
        assert!(is_near(a, 1.5 * half, 0.01) && is_near(b, a, 0.01));
        // Of 24 V it takes half of what it takes of 12.
        let takes = volts / table.resists(volts);
        let watts = 2.0 * a * a * (BipolarStepper::COIL + 0.64);
        assert!(is_near(takes * volts, watts, 0.05), "{takes}");
    }
}

#[test]
fn stepped_too_fast_it_hums_and_taken_there_slowly_it_goes() {
    let mut table = Table::new(12.0);
    table.set(DIR, true);
    table.limit.set(2.0);
    let took = table.walk(400, SHORT, |_| 1.0 / 2_000.0);
    assert!(took.abs() < 100.0, "{took}");
    let lost = table.lost();
    assert!(is_near(took + lost, 400.0, 1.0), "{took} {lost}");

    let mut table = Table::new(12.0);
    table.set(DIR, true);
    table.limit.set(2.0);
    let speed = |n: usize| {
        let near = u32::try_from(n.min(799 - n) + 1).unwrap();
        (2.0 * 6_000.0 * f64::from(near)).sqrt().min(2_000.0)
    };
    let took = table.walk(800, SHORT, |n| 1.0 / speed(n));
    assert!(is_near(took, 800.0, 0.5), "{took}");
}

#[test]
fn one_that_comes_too_soon_after_the_last_is_no_step() {
    let mut table = Table::new(12.0);
    table.set(DIR, true);
    // Low for half a microsecond between one and the next.
    let took = table.walk(8, Span::from_us(10), |_| 10.5e-6);
    assert!(is_near(took, 1.0, 0.1), "{took}");
}

#[test]
fn off_it_lets_go_of_the_motor_and_still_counts() {
    let mut table = Table::new(12.0);
    table.set(DIR, true);
    table.set(ENABLE, true);
    assert!(!table.is_on());
    assert_eq!(table.amperes(), [0.0; 2]);
    let from = table.steps();
    let took = table.walk(1, SHORT, |_| 0.01);
    assert!(is_near(took, 0.0, 0.01), "{took}");
    table.set(ENABLE, false);
    table.wait(100);
    let took = table.steps() - from;
    assert!(is_near(took, 1.0, 0.1), "{took}");
}

#[test]
fn what_it_takes_and_what_the_motor_does_are_seen_from_outside() {
    let mut table = Table::new(12.0);
    table.set(DIR, true);
    table.walk(100, SHORT, |_| 1.0 / 400.0);
    assert!(is_near(table.degrees(), 180.9, 0.2), "{}", table.degrees());
    let takes = 12.0 / table.resists(12.0);
    assert!(is_near(takes, 0.18, 0.02), "{takes}");
    table.walk(400, SHORT, |_| 1.0 / 3_000.0);
    let steps = table.motor().works().steps().unwrap();
    assert!(steps.lost > 100.0 && !steps.is_clashing);
    table.set(ENABLE, true);
    // What a board with no coil on takes, which is next to nothing.
    assert!(is_near(table.resists(12.0), 1e5, 1e-9));
}

#[test]
fn with_too_few_volts_for_the_motor_it_does_nothing() {
    let mut table = Table::new(5.0);
    assert!(!table.is_on());
    let took = table.walk(20, SHORT, |_| 0.01);
    assert!(is_near(took, 0.0, 0.01), "{took}");
}

#[test]
fn just_woken_it_takes_no_step_for_a_millisecond() {
    let mut driver = StepDriver::new(Dial::new(1.0));
    let mut set = |at: Time, pin: PinId, volts: f64| {
        let voltage = Some(Volt(volts));
        let mut out = Vec::new();
        while driver.advance(at, &mut out).unwrap() != Stop::Deadline {}
        driver.apply(at, Input::Pin { pin, voltage }).unwrap();
        while driver.advance(at, &mut out).unwrap() != Stop::Deadline {}
        // Which way the current of each coil is to go.
        let to = |leg| match driver.drives(leg) {
            Drive::HighZ => 0.0,
            Drive::Source { voltage, .. } => voltage.0,
        };
        [StepDriver::COIL_1, StepDriver::COIL_2].map(|[from, into]| to(from) - to(into))
    };
    let us = |us| Time::ZERO + Span::from_us(us);
    for (pin, volts) in [
        (StepDriver::GND, 0.0),
        (StepDriver::VDD, 5.0),
        (StepDriver::VMOT, 12.0),
        (StepDriver::SLEEP, 5.0),
        (StepDriver::RESET, 5.0),
        (StepDriver::DIR, 5.0),
    ] {
        set(us(0), pin, volts);
    }
    // Asleep until a moment ago, it takes no step yet.
    let before = set(us(500), StepDriver::STEP, 5.0);
    assert!(before[0] > 0.0 && before[1] > 0.0);
    set(us(1_000), StepDriver::STEP, 0.0);
    let after = set(us(1_500), StepDriver::STEP, 5.0);
    assert!(after[0] < 0.0 && after[1] > 0.0, "{after:?}");
}
