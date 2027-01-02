//! The chips that are mostly data, and have a little of their own besides: the
//! memory of a 555, what a microphone hears, and the cone of a speaker.

use behaviour::{Coded, Dial, Microphone, Speaker, Timer, Tone};
use protobench_conformance::{Scenario, check};
use protobench_contracts::{Drive, Engine, Input, Output, PinId, Span, Time, Volt};

fn us(us: u64) -> Time {
    Time::ZERO + Span::from_us(us)
}

fn volts(pin: PinId, at: Time, volts: f64) -> (Time, Input) {
    let voltage = Some(Volt(volts));
    (at, Input::Pin { pin, voltage })
}

/// Where a part brings one of its pins after each of these, in volts.
fn brings(part: &mut Coded, pin: PinId, inputs: &[(Time, Input)]) -> Vec<f64> {
    let mut at = f64::NAN;
    let mut all = Vec::new();
    for (time, input) in inputs {
        let mut out = Vec::new();
        part.advance(*time, &mut out).unwrap();
        part.apply(*time, *input).unwrap();
        // What it says comes right after, and before the next.
        part.advance(*time + Span::from_us(1), &mut out).unwrap();
        for output in out {
            if let Output::Drive { pin: of, drive } = output
                && of == pin
                && let Drive::Source { voltage, .. } = drive
            {
                at = voltage.0;
            }
        }
        all.push(at);
    }
    all
}

#[test]
fn a_555_remembers_which_of_its_two_comparators_spoke_last() {
    let script = [
        volts(Timer::GND, us(1), 0.0),
        volts(Timer::RESET, us(2), 5.0),
        // It is fed with its capacitor empty, so it turns on.
        volts(Timer::UNDER, us(3), 5.0),
        volts(Timer::VCC, us(4), 5.0),
        volts(Timer::UNDER, us(100), 0.0),
        // Over two thirds: off, and it stays so on the way down.
        volts(Timer::OVER, us(200), 5.0),
        volts(Timer::OVER, us(210), 0.0),
        // Under one third: on.
        volts(Timer::UNDER, us(300), 5.0),
        // Both at once, as with a capacitor that is no longer there: still on.
        volts(Timer::OVER, us(310), 5.0),
        volts(Timer::UNDER, us(320), 0.0),
        volts(Timer::OVER, us(330), 0.0),
        volts(Timer::UNDER, us(400), 5.0),
        // And its reset wins over all.
        volts(Timer::RESET, us(410), 0.0),
    ];
    let went = brings(&mut Timer::new(), Timer::ON, &script);
    let on = [5.0, 5.0, 0.0, 0.0, 5.0, 5.0, 0.0, 0.0, 5.0, 0.0];
    assert_eq!(went[3..], on);

    let scenario = Scenario {
        length: Span::from_us(500),
        inputs: script.to_vec(),
    };
    check(|| Box::new(Timer::new()), &scenario).unwrap();
}

#[test]
fn a_microphone_swings_about_half_of_its_supply() {
    let fed = |loud: f64| {
        let mut part = Microphone::new(Dial::new(loud));
        part.apply(us(0), volts(Microphone::GND, us(0), 0.0).1)
            .unwrap();
        part.apply(us(1), volts(Microphone::VCC, us(1), 5.0).1)
            .unwrap();
        let mut all = Vec::new();
        for step in 0..400 {
            let mut out = Vec::new();
            part.advance(us(step * 20 + 20), &mut out).unwrap();
            for output in out {
                if let Output::Drive {
                    pin: Microphone::OUT,
                    drive: Drive::Source { voltage, .. },
                } = output
                {
                    all.push(voltage.0);
                }
            }
        }
        let most = all.iter().copied().fold(f64::MIN, f64::max);
        let least = all.iter().copied().fold(f64::MAX, f64::min);
        (least, most)
    };
    assert_eq!(fed(0.0), (2.5, 2.5));
    let (least, most) = fed(0.4);
    assert!((least - 1.5).abs() < 0.01, "{least}");
    assert!((most - 3.5).abs() < 0.01, "{most}");

    let scenario = Scenario {
        length: Span::from_us(12_000),
        inputs: vec![
            volts(Microphone::GND, us(5), 0.0),
            volts(Microphone::VCC, us(10), 5.0),
            volts(Microphone::VCC, us(9_000), 0.0),
        ],
    };
    check(|| Box::new(Microphone::new(Dial::new(0.4))), &scenario).unwrap();
}

#[test]
fn a_speaker_tells_the_note_of_a_sine_and_how_far_it_swings() {
    let tone = Tone::new();
    let mut ear = Speaker::new(&tone);
    ear.apply(us(0), volts(Speaker::MINUS, us(0), 0.0).1)
        .unwrap();
    // 250 Hz in 40 steps, half a volt to each side: it goes up and down and
    // not from one end to the other, and below its minus too.
    for step in 0..400_u32 {
        let at = us(u64::from(step) * 100 + 100);
        let turn = f64::from(step) / 40.0 * std::f64::consts::TAU;
        ear.apply(at, volts(Speaker::PLUS, at, 0.5 * turn.sin()).1)
            .unwrap();
    }
    let hertz = tone.hertz(us(40_000)).unwrap();
    assert!((hertz - 250.0).abs() < 0.5, "{hertz}");
    assert!((tone.swing() - 1.0).abs() < 0.01, "{}", tone.swing());
}
