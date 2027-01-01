//! The geared stepper motor and its board, by what is put on their pins.

use behaviour::{Coded, GearedStepper};
use protobench_contracts::{Engine, Input, PinId, Span, Time, Volt};

/// The coils on in each step, IN1 in bit 0: two at a time, and in half steps.
const WHOLE: [u8; 4] = [0b0011, 0b0110, 0b1100, 0b1001];
const HALF: [u8; 8] = [
    0b0001, 0b0011, 0b0010, 0b0110, 0b0100, 0b1100, 0b1000, 0b1001,
];

/// What a coil that is on takes of 5 V, in amperes: the coil, and the light of
/// it on the board.
const ONE: f64 = 4.0 / 50.0 + 5.0 * 0.6e-3;

/// How many steps its shaft turned.
fn steps(motor: &Coded) -> f64 {
    motor.works().moves().angle / 360.0 * GearedStepper::STEPS
}

/// How many it was told to take and did not.
fn lost(motor: &Coded) -> f64 {
    motor.works().steps().unwrap().lost
}

fn is_clashing(motor: &Coded) -> bool {
    motor.works().steps().unwrap().is_clashing
}

/// What it takes of so many volts, in amperes.
fn amperes(motor: &mut Coded, volts: f64) -> f64 {
    motor.resists(volts).map_or(0.0, |ohms| volts / ohms)
}

/// A motor on its board, and a hand that steps it.
struct Table {
    motor: Coded,
    at: Time,
    step: usize,
}

impl Table {
    /// Fed with so many volts, its first step taken and at rest there.
    fn fed(volts: f64, steps: &[u8]) -> Self {
        let mut table = Self {
            motor: GearedStepper::new(),
            at: Time::ZERO,
            step: 0,
        };
        table.set(GearedStepper::VCC, volts);
        table.coils(steps[0]);
        table.wait(Span::from_ms(100));
        table
    }

    fn set(&mut self, pin: PinId, volts: f64) {
        let voltage = Some(Volt(volts));
        let input = Input::Pin { pin, voltage };
        self.motor.apply(self.at, input).unwrap();
    }

    fn coils(&mut self, on: u8) {
        for (n, pin) in GearedStepper::IN.into_iter().enumerate() {
            self.set(pin, if on >> n & 1 == 1 { 5.0 } else { 0.0 });
        }
    }

    fn wait(&mut self, span: Span) {
        self.at = self.at + span;
        self.motor.advance(self.at, &mut Vec::new()).unwrap();
    }

    /// So many steps, each a while after the one before, and then a rest.
    /// Answers how many the motor took.
    fn walk(&mut self, order: &[u8], count: usize, every: impl Fn(usize) -> f64) -> f64 {
        let from = steps(&self.motor);
        self.walk_on(order, count, every);
        self.wait(Span::from_ms(100));
        steps(&self.motor) - from
    }

    /// The same, with no rest.
    fn walk_on(&mut self, order: &[u8], count: usize, every: impl Fn(usize) -> f64) {
        for n in 0..count {
            self.step += 1;
            self.coils(order[self.step % order.len()]);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            self.wait(Span::from_ns((every(n) * 1e9) as u64));
        }
    }
}

#[test]
fn it_takes_every_step_it_has_time_for() {
    let mut table = Table::fed(5.0, &WHOLE);
    let took = table.walk(&WHOLE, 400, |_| 1.0 / 300.0);
    assert!((took - 400.0).abs() < 0.5, "{took}");
    assert!(lost(&table.motor).abs() < 0.1);
    // 32 steps to a turn of the motor, and 63.68 turns of it to one of the
    // shaft.
    let turned = table.motor.works().moves().angle;
    assert!((turned - 400.0 / 2037.9 * 360.0).abs() < 0.2, "{turned}");
}

#[test]
fn the_same_steps_the_other_way_around_bring_it_back() {
    let mut table = Table::fed(5.0, &WHOLE);
    let start = steps(&table.motor);
    table.walk(&WHOLE, 40, |_| 1.0 / 300.0);
    let back: Vec<u8> = WHOLE.into_iter().rev().collect();
    // The last of the walk is the first of this one.
    table.step = back.iter().position(|on| *on == WHOLE[0]).unwrap();
    let took = table.walk(&back, 40, |_| 1.0 / 300.0);
    assert!((took + 40.0).abs() < 0.5, "{took}");
    assert!((steps(&table.motor) - start).abs() < 0.5);
}

/// What its makers promise, from a standstill: half steps, 600 a second.
#[test]
fn it_starts_as_fast_as_its_datasheet_says() {
    let mut table = Table::fed(5.0, &HALF);
    let took = table.walk(&HALF, 600, |_| 1.0 / 600.0);
    assert!((took - 300.0).abs() < 0.5, "{took}");
}

#[test]
fn stepped_too_fast_it_hums_and_stays_and_goes_on_once_it_can() {
    let mut table = Table::fed(5.0, &WHOLE);
    let took = table.walk(&WHOLE, 1_000, |_| 1.0 / 1_500.0);
    assert!(took.abs() < 100.0, "{took}");
    // And it knows what it did not do.
    let lost = lost(&table.motor);
    assert!((took + lost - 1_000.0).abs() < 1.0, "{took} and {lost}");
    let took = table.walk(&WHOLE, 200, |_| 1.0 / 300.0);
    assert!((took - 200.0).abs() < 1.0, "{took}");
}

/// A program puts its pins up one by one. The first alone points straight to
/// the other side, which is as near one way as the other.
#[test]
fn a_pin_that_goes_up_before_the_others_loses_no_step() {
    for first in [0b0100, 0b0010] {
        let mut table = Table::fed(5.0, &[0]);
        table.coils(first);
        table.wait(Span::from_us(5));
        table.coils(0b0110);
        table.wait(Span::from_ms(100));
        table.step = 1;
        let took = table.walk(&WHOLE, 40, |_| 1.0 / 300.0);
        assert!((took - 40.0).abs() < 0.5, "{took}");
        assert!(lost(&table.motor).abs() < 0.1, "{}", lost(&table.motor));
    }
}

/// Why `AccelStepper` exists.
#[test]
fn taken_there_little_by_little_it_goes_faster_than_it_starts() {
    let fast = 900.0;
    let took = Table::fed(5.0, &WHOLE).walk(&WHOLE, 2_000, |_| 1.0 / fast);
    assert!(took < 1_000.0, "{took}");
    // 1,000 steps a second, each second, and as slowly down again.
    let speed = |n: usize| {
        let near = u32::try_from(n.min(1_999 - n) + 1).unwrap();
        (2.0 * 1_000.0 * f64::from(near)).sqrt().min(fast)
    };
    let mut table = Table::fed(5.0, &WHOLE);
    let took = table.walk(&WHOLE, 2_000, |n| 1.0 / speed(n));
    assert!((took - 2_000.0).abs() < 1.0, "{took}");
}

/// What a sketch does that gives `Stepper` the pins as they are printed: IN1
/// with IN3, and IN2 with IN4, undo each other, and each step left is half a
/// turn of the field, which is as near one way as the other. The coils pull
/// the same whichever way it is told to go, so it goes the same way too.
#[test]
fn coils_in_the_wrong_order_fight_and_do_not_say_which_way() {
    // From the last of these, there and back.
    let there = [0b0101, 0b0110, 0b1010, 0b1001];
    let back = [0b1010, 0b0110, 0b0101, 0b1001];
    let ends = [there, back].map(|order| {
        let mut table = Table::fed(5.0, &[0b1001]);
        table.step = 3;
        table.walk(&order, 400, |_| 1.0 / 300.0);
        // For how long is told by the test beside the code.
        assert!(is_clashing(&table.motor));
        steps(&table.motor)
    });
    assert!((ends[0] - ends[1]).abs() < 1e-9, "{ends:?}");
    // In the right order no coil undoes another.
    let mut table = Table::fed(5.0, &WHOLE);
    for _ in 0..400 {
        table.walk_on(&WHOLE, 1, |_| 1.0 / 300.0);
        assert!(!is_clashing(&table.motor));
    }
}

#[test]
fn with_less_than_its_volts_it_is_weaker_and_with_none_it_is_dead() {
    let took = Table::fed(5.0, &WHOLE).walk(&WHOLE, 400, |_| 1.0 / 500.0);
    assert!((took - 400.0).abs() < 1.0, "{took}");
    let took = Table::fed(3.0, &WHOLE).walk(&WHOLE, 400, |_| 1.0 / 500.0);
    assert!(took < 200.0, "{took}");
    let mut table = Table::fed(0.0, &WHOLE);
    assert!(table.walk(&WHOLE, 40, |_| 0.01).abs() < 1e-9);
    // What a board with no coil on takes, which is next to nothing.
    assert!(amperes(&mut table.motor, 0.0).abs() < 1e-9);
    assert_eq!(table.motor.resists(5.0), Some(1e5));
}

/// More than a pin gives: 40 mA is the most one takes.
#[test]
fn it_takes_what_its_coils_do() {
    let mut table = Table::fed(5.0, &WHOLE);
    let takes = amperes(&mut table.motor, 5.0);
    assert!((takes - 2.0 * ONE).abs() < 1e-9, "{takes} A");
    assert!((0.15..0.18).contains(&takes), "{takes} A");
    let mut table = Table::fed(5.0, &HALF);
    assert!((0.07..0.09).contains(&amperes(&mut table.motor, 5.0)));
    table.coils(0);
    assert_eq!(table.motor.resists(5.0), Some(1e5));
}

/// A chip of 3.3 V drives the board; a pin that is let go does not.
#[test]
fn an_input_is_on_from_two_volts() {
    let mut table = Table::fed(5.0, &[0]);
    let first = GearedStepper::IN[0];
    for (volts, on) in [(1.5, false), (3.3, true), (1.5, true), (0.8, false)] {
        table.set(first, volts);
        let takes = amperes(&mut table.motor, 5.0);
        assert_eq!(takes > 0.9 * ONE, on, "{volts} V");
    }
}

#[test]
fn at_rest_it_asks_for_nothing() {
    let mut table = Table::fed(5.0, &WHOLE);
    table.wait(Span::from_ms(500));
    assert_eq!(table.motor.next_event(), None);
    table.coils(WHOLE[1]);
    assert!(table.motor.next_event().is_some());
}

/// It says nothing on its pins, so what is compared is all it is at: the same
/// however time is cut up, after a reset, and from any instant gone back to.
#[test]
fn the_same_run_ends_the_same_however_it_is_cut() {
    let mut inputs = Vec::new();
    let mut set = |us, pin, volts| {
        let voltage = Some(Volt(volts));
        inputs.push((Time::ZERO + Span::from_us(us), Input::Pin { pin, voltage }));
    };
    set(10, GearedStepper::VCC, 5.0);
    for (n, on) in (0..).zip(WHOLE.into_iter().chain([0b1111, 0b0011])) {
        for (bit, pin) in GearedStepper::IN.into_iter().enumerate() {
            let volts = if on >> bit & 1 == 1 { 5.0 } else { 0.0 };
            set(100 + 2_730 * n, pin, volts);
        }
    }
    let end = Time::ZERO + Span::from_ms(18);
    let state = |motor: &Coded| {
        let mut kept = Vec::new();
        motor.snapshot(&mut kept).unwrap();
        kept
    };
    // From the input that comes next on, never further than `slice` at once.
    let run = |motor: &mut Coded, from: usize, slice: Span| {
        let last = (end, None);
        let all = inputs[from..].iter().map(|(at, input)| (*at, Some(*input)));
        for (at, input) in all.chain([last]) {
            while motor.now() < at {
                let next = (motor.now() + slice).min(at);
                motor.advance(next, &mut Vec::new()).unwrap();
            }
            if let Some(input) = input {
                motor.apply(at, input).unwrap();
            }
        }
        state(motor)
    };
    let whole = Span::from_ms(18);
    let mut motor = GearedStepper::new();
    let ends = run(&mut motor, 0, whole);
    assert!(steps(&motor) > 1.0 && is_clashing(&motor));
    for us in [7, 333, 1_009] {
        let cut = run(&mut GearedStepper::new(), 0, Span::from_us(us));
        assert_eq!(cut, ends, "every {us} us");
    }
    motor.reset();
    assert_eq!(run(&mut motor, 0, whole), ends);
    // Half way, in the middle of a step.
    let mut half = GearedStepper::new();
    for (at, input) in &inputs[..11] {
        half.advance(*at, &mut Vec::new()).unwrap();
        half.apply(*at, *input).unwrap();
    }
    let kept = state(&half);
    motor.rewind(&mut &kept[..]).unwrap();
    assert_eq!(run(&mut motor, 11, whole), ends);
}

/// That its coils fought is told for a second after.
#[test]
fn its_shaft_shows_what_it_does() {
    let mut table = Table::fed(5.0, &WHOLE);
    table.walk(&WHOLE, 200, |_| 1.0 / 300.0);
    assert!(table.motor.works().moves().angle > 30.0 && !is_clashing(&table.motor));
    // As long as a program takes from a pin to the next is no fight.
    table.coils(0b0101);
    table.wait(Span::from_us(20));
    table.coils(WHOLE[0]);
    table.wait(Span::from_ms(1));
    assert!(!is_clashing(&table.motor));
    table.coils(0b0101);
    table.wait(Span::from_ms(3));
    assert!(is_clashing(&table.motor));
    table.coils(WHOLE[0]);
    table.wait(Span::from_ms(900));
    assert!(is_clashing(&table.motor));
    table.wait(Span::from_ms(200));
    assert!(!is_clashing(&table.motor));
    // Stepped much too fast, what it did not take is there too.
    table.walk(&WHOLE, 400, |_| 1.0 / 3_000.0);
    let lost = lost(&table.motor);
    assert!(lost > 100.0, "{lost}");
}
