//! The drivers of DC motors, with a motor of 20 Ω between two of their outputs.

mod rig;

use behaviour::Dial;
use protobench_contracts::Span;
use rig::Rig;

const MOTOR: f64 = 20.0;

fn is_near(a: f64, b: f64, by: f64) -> bool {
    (a - b).abs() < by
}

/// An L293D at 9 V, with its first motor told so.
fn l293d(enable: f64, in1: f64, in2: f64) -> Rig {
    let volts = [
        ("GND", 0.0),
        ("VCC", 5.0),
        ("VMOT", 9.0),
        ("EN1", enable),
        ("IN1", in1),
        ("IN2", in2),
    ];
    Rig::new("l293d", &[], &volts, &[("OUT1", "OUT2", MOTOR)])
}

#[test]
fn an_l293d_turns_a_motor_either_way_and_keeps_two_volts() {
    // 0.9 and 0.7 V, and 0.83 ohms on either side of 20.
    let amperes = (9.0 - 1.6) / (MOTOR + 1.66);
    let ahead = l293d(5.0, 5.0, 0.0).across("OUT1", "OUT2");
    assert!(is_near(ahead, amperes * MOTOR, 0.01), "{ahead}");
    let back = l293d(5.0, 0.0, 5.0).across("OUT1", "OUT2");
    assert!(is_near(back, -ahead, 1e-3), "{back}");
    for (enable, in1, in2) in [(5.0, 5.0, 5.0), (5.0, 0.0, 0.0), (0.0, 5.0, 0.0)] {
        let still = l293d(enable, in1, in2).across("OUT1", "OUT2");
        assert!(is_near(still, 0.0, 1e-3), "{still}");
    }
}

#[test]
fn what_a_motor_takes_comes_out_of_its_supply() {
    let mut rig = l293d(5.0, 5.0, 0.0);
    let amperes = rig.across("OUT1", "OUT2") / MOTOR;
    let takes = rig.amperes(9.0);
    assert!(is_near(takes, amperes + 0.002, 0.03 * amperes), "{takes}");
    let takes = l293d(0.0, 5.0, 0.0).amperes(9.0);
    assert!(takes < 0.003, "{takes}");
}

#[test]
fn half_of_the_time_on_it_takes_half() {
    let mut rig = l293d(0.0, 5.0, 0.0);
    rig.beat("EN1", Span::from_us(500));
    let whole = (9.0 - 1.6) / (MOTOR + 1.66);
    rig.wait(Span::from_ms(2));
    rig.amperes(9.0);
    // However the beat falls on the milliseconds it is counted by.
    for ms in 0..30 {
        rig.wait(Span::from_ms(1));
        let takes = rig.amperes(9.0);
        assert!(is_near(takes, 0.5 * whole, 0.03 * whole), "{ms}: {takes}");
    }
}

#[test]
fn an_output_that_is_low_is_no_source() {
    // A motor from an output to ground: with that output low it gets nothing,
    // and not the volt the output keeps for what goes into it.
    let volts = [
        ("GND", 0.0),
        ("VCC", 5.0),
        ("VMOT", 9.0),
        ("EN1", 5.0),
        ("IN1", 0.0),
    ];
    let rig = Rig::new("l293d", &[], &volts, &[("OUT1", "GND", MOTOR)]);
    assert!(is_near(rig.volts("OUT1"), 0.0, 1e-3));
    // And from the supply it keeps it.
    let rig = Rig::new("l293d", &[], &volts, &[("VMOT", "OUT1", MOTOR)]);
    let amperes = (9.0 - 0.7) / (MOTOR + 0.83);
    let out = rig.volts("OUT1");
    assert!(is_near(out, 0.7 + 0.83 * amperes, 0.01), "{out}");
}

#[test]
fn an_input_of_an_l293d_that_is_left_loose_is_high() {
    let volts = [("GND", 0.0), ("VCC", 5.0), ("VMOT", 9.0), ("IN2", 0.0)];
    let rig = Rig::new("l293d", &[], &volts, &[("OUT1", "OUT2", MOTOR)]);
    assert!(rig.across("OUT1", "OUT2") > 6.0);
}

/// An L298N board at so many volts, its caps on or not.
fn l298n(volts: f64, caps: [bool; 2], more: &[(&str, f64)]) -> Rig {
    let [enables, regulator] = caps.map(|on| Dial::new(if on { 0.0 } else { 1.0 }));
    let mut all = vec![("GND", 0.0), ("12V", volts), ("IN1", 5.0), ("IN2", 0.0)];
    all.extend(more);
    let settings = [("enables", enables), ("regulator", regulator)];
    Rig::new("l298n", &settings, &all, &[("OUT1", "OUT2", MOTOR)])
}

#[test]
fn an_l298n_makes_its_own_five_volts_and_holds_its_motors_on() {
    let rig = l298n(12.0, [true; 2], &[]);
    assert!(is_near(rig.volts("5V"), 5.0, 0.01));
    let amperes = (12.0 - 1.6) / (MOTOR + 0.95);
    let motor = rig.across("OUT1", "OUT2");
    assert!(is_near(motor, amperes * MOTOR, 0.01), "{motor}");
    // With too little it makes less, and below what it works with, nothing.
    assert!(is_near(l298n(6.5, [true; 2], &[]).volts("5V"), 4.5, 0.01));
    let low = l298n(5.0, [true; 2], &[]);
    assert!(is_near(low.across("OUT1", "OUT2"), 0.0, 1e-3));
}

#[test]
fn without_its_caps_an_l298n_waits_to_be_fed_and_told() {
    let none = l298n(12.0, [true, false], &[]).across("OUT1", "OUT2");
    assert!(is_near(none, 0.0, 1e-3));
    let fed = [("5V", 5.0), ("ENA", 0.0)];
    let off = l298n(12.0, [false; 2], &fed).across("OUT1", "OUT2");
    assert!(is_near(off, 0.0, 1e-3));
    let fed = [("5V", 5.0), ("ENA", 5.0)];
    assert!(l298n(12.0, [false; 2], &fed).across("OUT1", "OUT2") > 9.0);
}

/// A TB6612 at 6 V, its first motor told so.
fn tb6612(standby: f64, [in1, in2, pwm]: [f64; 3]) -> Rig {
    let volts = [
        ("GND", 0.0),
        ("VCC", 5.0),
        ("VM", 6.0),
        ("STBY", standby),
        ("AIN1", in1),
        ("AIN2", in2),
        ("PWMA", pwm),
    ];
    Rig::new("tb6612", &[], &volts, &[("AO1", "AO2", MOTOR)])
}

#[test]
fn a_tb6612_gives_a_motor_almost_all_there_is() {
    let whole = 6.0 * MOTOR / (MOTOR + 0.5);
    let ahead = tb6612(5.0, [5.0, 0.0, 5.0]).across("AO1", "AO2");
    assert!(is_near(ahead, whole, 0.01), "{ahead}");
    let back = tb6612(5.0, [0.0, 5.0, 5.0]).across("AO1", "AO2");
    assert!(is_near(back, -whole, 0.01), "{back}");
    let asleep = tb6612(0.0, [5.0, 0.0, 5.0]).across("AO1", "AO2");
    assert!(is_near(asleep, 0.0, 1e-3), "{asleep}");
}

#[test]
fn a_tb6612_holds_a_motor_back_or_lets_it_run_on() {
    // Both outputs low, or nowhere. Its legs 3 and 4 are they.
    for (inputs, holds) in [
        ([5.0, 5.0, 5.0], true),
        ([5.0, 5.0, 0.0], true),
        ([5.0, 0.0, 0.0], true),
        ([0.0, 0.0, 5.0], false),
    ] {
        let mut rig = tb6612(5.0, inputs);
        rig.wait(Span::from_ms(1));
        assert_eq!([3, 4].map(|leg| rig.drives(leg)), [holds; 2], "{inputs:?}");
        assert!(is_near(rig.across("AO1", "AO2"), 0.0, 1e-3));
    }
}
