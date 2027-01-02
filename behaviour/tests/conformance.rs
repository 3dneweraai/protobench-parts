//! Every part that has code passes the checks of an engine, and goes back in
//! time to exactly where it was.

use behaviour::{
    Adapter, Buzzer, Clock, Coded, Dht, Dial, Lcd, Motion, Oled, Panel, Ranger, Screen, Servo,
    Strip, Tft, Thermometer, Tone, eight_lights,
};
use protobench_conformance::{Scenario, check};
use protobench_contracts::{Engine, EngineError, Input, PinId, Span, Time, Volt};

mod wires;

fn at_ms(ms: u64) -> Time {
    Time::ZERO + Span::from_ms(ms)
}

fn volts(pin: PinId, at: Time, volts: f64) -> (Time, Input) {
    let voltage = Some(Volt(volts));
    (at, Input::Pin { pin, voltage })
}

#[test]
fn supply() {
    // Joined to the ground, then with too much on it, then with nothing.
    let scenario = Scenario {
        length: Span::from_ms(1_500),
        inputs: vec![
            volts(Adapter::MINUS, at_ms(2), 0.0),
            volts(Adapter::PLUS, at_ms(2), 11.8),
            volts(Adapter::PLUS, at_ms(30), 0.0),
            volts(Adapter::PLUS, at_ms(1_100), 12.0),
        ],
    };
    check(|| Box::new(Adapter::new(12.0)), &scenario).unwrap();
}

#[test]
fn ranger() {
    let us = |us| Time::ZERO + Span::from_us(us);
    let scenario = Scenario {
        length: Span::from_ms(20),
        inputs: vec![
            volts(Ranger::VCC, us(10), 5.0),
            volts(Ranger::TRIG, us(100), 5.0),
            volts(Ranger::TRIG, us(110), 0.0),
            volts(Ranger::TRIG, us(9_000), 5.0),
            volts(Ranger::TRIG, us(9_020), 0.0),
        ],
    };
    check(|| Box::new(Ranger::new(Dial::new(20.0))), &scenario).unwrap();
}

#[test]
fn motion() {
    let scenario = Scenario {
        length: Span::from_ms(60),
        inputs: vec![
            volts(Motion::VCC, at_ms(5), 5.0),
            volts(Motion::VCC, at_ms(40), 0.0),
        ],
    };
    check(|| Box::new(Motion::new(Dial::new(1.0))), &scenario).unwrap();
}

#[test]
fn a_pulse_says_where_a_servo_goes() {
    // It says nothing on its pins, so there is no trace to compare.
    let mut servo = Servo::new();
    for (at, input) in [
        volts(Servo::GND, at_ms(0), 0.0),
        volts(Servo::VCC, at_ms(1), 5.0),
        volts(Servo::SIGNAL, at_ms(2), 5.0),
        volts(Servo::SIGNAL, at_ms(4), 0.0),
    ] {
        servo.apply(at, input).unwrap();
    }
    let told = servo.told();
    assert!((told - 135.0).abs() < 1e-6, "{told}");
}

/// What an engine is at.
fn state(engine: &dyn Engine) -> Vec<u8> {
    let mut kept = Vec::new();
    engine.snapshot(&mut kept).unwrap();
    kept
}

/// For those that say nothing on their pins, so that the checks above have
/// nothing to go by: every instant of a script is gone back to from its end,
/// in another engine too, and done again from there.
fn goes_back(make: impl Fn() -> Box<dyn Engine>, inputs: &[(Time, Input)]) {
    let mut engine = make();
    let mut kept = vec![state(&*engine)];
    for (at, input) in inputs {
        let mut out = Vec::new();
        engine.advance(*at, &mut out).unwrap();
        assert_eq!(out, []);
        engine.apply(*at, *input).unwrap();
        kept.push(state(&*engine));
    }
    for (done, before) in kept.iter().enumerate() {
        for engine in [&mut engine, &mut make()] {
            engine.rewind(&mut &before[..]).unwrap();
            assert_eq!(&state(&**engine), before, "after {done} inputs");
            for (n, (at, input)) in inputs.iter().enumerate().skip(done) {
                engine.advance(*at, &mut Vec::new()).unwrap();
                engine.apply(*at, *input).unwrap();
                assert_eq!(state(&**engine), kept[n + 1], "{n} from {done}");
            }
        }
    }
}

#[test]
fn a_servo_and_a_coil_go_back_to_where_they_were() {
    let us = |us| Time::ZERO + Span::from_us(us);
    let mut inputs = vec![volts(Servo::VCC, us(10), 5.0)];
    for (n, width) in [(1, 700), (2, 1_500), (3, 2_100)] {
        let rises = n * 20_000;
        inputs.push(volts(Servo::SIGNAL, us(rises), 5.0));
        inputs.push(volts(Servo::SIGNAL, us(rises + width), 0.0));
    }
    goes_back(|| Box::new(Servo::new()), &inputs);

    let mut inputs = vec![volts(PinId(1), us(5), 0.0)];
    for n in 1..9 {
        let up = if n % 2 == 1 { 5.0 } else { 0.0 };
        inputs.push(volts(PinId(0), us(n * n * 300), up));
    }
    let tone = Tone::new();
    goes_back(|| Box::new(Buzzer::new(&tone)), &inputs);
    assert_eq!(tone.rises(), 4);
}

#[test]
fn the_state_of_another_part_is_refused_and_so_is_half_of_one() {
    let mut sensor = Ranger::new(Dial::new(20.0));
    let kept = state(&sensor);
    let unfit = EngineError::from(protobench_contracts::Unfit);
    let half = &kept[..kept.len() / 2];
    assert_eq!(sensor.rewind(&mut &half[..]), Err(unfit));
}

#[test]
fn lcd() {
    let (ground, supply) = (Lcd::GND, Lcd::VCC);
    let (sda, scl) = (Lcd::SDA, Lcd::SCL);
    let us = |us| Time::ZERO + Span::from_us(us);
    let mut script = wires::Script::default();
    script.wait(Span::from_ms(20));
    // Still taking eight bits at a time, where 0x0F turns it on with a
    // cursor that blinks: that is something it does by itself.
    script.write(Lcd::ADDRESS, &[0x0c, 0x08]);
    script.read(Lcd::ADDRESS, 2);
    // Somebody else is called, and then power goes in the middle of an answer.
    script.write(0x3c, &[0xa5]);
    script.wait(Span::from_ms(600));
    let cut = script.at + wires::quarters(35);
    script.write(Lcd::ADDRESS, &[0x00]);
    script.wait(Span::from_ms(300));
    script.start();
    script.send(0x4e);
    script.again();
    script.send(0x4f);
    script.receive(false);
    script.stop();
    let mut inputs = vec![
        volts(ground, us(5), 0.0),
        volts(supply, us(10), 5.0),
        volts(sda, us(20), 5.0),
        volts(scl, us(20), 5.0),
        volts(supply, cut, 0.0),
        volts(supply, cut + Span::from_ms(100), 5.0),
    ];
    inputs.extend(script.inputs(sda, scl));
    inputs.sort_by_key(|(at, _)| *at);
    let scenario = Scenario {
        length: script.at - Time::ZERO,
        inputs,
    };
    let screen = Screen::new();
    check(|| Box::new(Lcd::new(&screen)), &scenario).unwrap();
    assert!(scenario.length > Span::from_ms(900));
    // It ended fed, lit, and as it starts: with nothing on the glass.
    assert!(screen.is_lit());
    assert_eq!(screen.lines(), [" ".repeat(16), " ".repeat(16)]);
}

#[test]
fn oled() {
    let (ground, supply) = (Oled::GND, Oled::VCC);
    let (sda, scl) = (Oled::SDA, Oled::SCL);
    let us = |us| Time::ZERO + Span::from_us(us);
    let mut script = wires::Script::default();
    script.wait(Span::from_ms(2));
    // On, a few bytes of the picture, and what it says of itself.
    script.write(Oled::ADDRESS, &[0x00, 0x8d, 0x14, 0x20, 0x00, 0xaf]);
    script.write(Oled::ADDRESS, &[0x40, 0xff, 0x81, 0x00, 0x18]);
    script.read(Oled::ADDRESS, 1);
    // Somebody else is called, and then power goes in the middle of a byte.
    script.write(0x27, &[0x08]);
    script.wait(Span::from_ms(3));
    let cut = script.at + wires::quarters(35);
    script.write(Oled::ADDRESS, &[0x40, 0xaa, 0x55]);
    script.wait(Span::from_ms(30));
    script.start();
    script.send(0x78);
    script.send(0x80);
    script.send(0xa7);
    script.again();
    script.send(0x79);
    script.receive(false);
    script.stop();
    let mut inputs = vec![
        volts(ground, us(5), 0.0),
        volts(supply, us(10), 5.0),
        volts(sda, us(20), 5.0),
        volts(scl, us(20), 5.0),
        volts(supply, cut, 0.0),
        volts(supply, cut + Span::from_ms(10), 5.0),
    ];
    inputs.extend(script.inputs(sda, scl));
    inputs.sort_by_key(|(at, _)| *at);
    let scenario = Scenario {
        length: script.at - Time::ZERO,
        inputs,
    };
    let panel = Panel::new();
    check(|| Box::new(Oled::new(&panel)), &scenario).unwrap();
    // It ended fed and as power leaves it: off, whatever is in its memory.
    assert!(!panel.is_on());
    assert_eq!(panel.count(), 0);
}

#[test]
fn clocks() {
    let start = protobench_library::date::read("2026-12-31T23:59:58").unwrap();
    // Where each keeps what makes its pin move: 1,024 times a second, and
    // 4,096.
    for (id, control) in [("ds3231", [0x0e, 0x08]), ("ds1307", [0x07, 0x11])] {
        let us = |us| Time::ZERO + Span::from_us(us);
        let mut script = wires::Script::default();
        script.wait(Span::from_ms(2));
        script.write(Clock::ADDRESS, &[0x00]);
        script.read(Clock::ADDRESS, 7);
        script.write(Clock::ADDRESS, &control);
        script.wait(Span::from_ms(5));
        // Power goes in the middle of a byte, and it goes on by its battery.
        let cut = script.at + wires::quarters(35);
        script.write(Clock::ADDRESS, &[0x00, 0x30]);
        script.wait(Span::from_ms(20));
        script.write(Clock::ADDRESS, &[0x00]);
        script.read(Clock::ADDRESS, 3);
        let mut inputs = vec![
            volts(Clock::GND, us(5), 0.0),
            volts(Clock::VCC, us(10), 5.0),
            volts(Clock::SDA, us(20), 5.0),
            volts(Clock::SCL, us(20), 5.0),
            volts(Clock::VCC, cut, 0.0),
            volts(Clock::VCC, cut + Span::from_ms(10), 5.0),
        ];
        inputs.extend(script.inputs(Clock::SDA, Clock::SCL));
        inputs.sort_by_key(|(at, _)| *at);
        let scenario = Scenario {
            length: script.at - Time::ZERO,
            inputs,
        };
        let make = || Box::new(Clock::new(id, start, true)) as Box<_>;
        check(make, &scenario).unwrap();
    }
}

#[test]
fn dht() {
    for (id, held) in [("dht11", 18_000), ("dht22", 1_000)] {
        let us = |us| Time::ZERO + Span::from_us(us);
        // The wire is up; it is asked, too early and then in time; the wire
        // follows what the sensor does to it for a while; and power goes in
        // the middle of the answer and comes back.
        let asked = 1_200_000;
        let let_go = asked + held;
        let mut inputs = vec![
            volts(Dht::GND, us(5), 0.0),
            volts(Dht::VCC, us(10), 5.0),
            volts(Dht::DATA, us(20), 5.0),
            volts(Dht::DATA, us(400_000), 0.0),
            volts(Dht::DATA, us(400_000 + held), 5.0),
            volts(Dht::DATA, us(asked), 0.0),
            volts(Dht::DATA, us(let_go), 5.0),
            volts(Dht::DATA, us(let_go + 30), 0.0),
            volts(Dht::DATA, us(let_go + 110), 5.0),
            volts(Dht::DATA, us(let_go + 190), 0.0),
            volts(Dht::VCC, us(let_go + 1_000), 0.0),
            volts(Dht::VCC, us(let_go + 50_000), 5.0),
            volts(Dht::DATA, us(let_go + 50_000), 5.0),
        ];
        inputs.sort_by_key(|(at, _)| *at);
        let scenario = Scenario {
            length: Span::from_ms(1_400),
            inputs,
        };
        let make = || Box::new(Dht::new(id, Dial::new(21.0), Dial::new(45.0))) as Box<_>;
        check(make, &scenario).unwrap();
    }
}

#[test]
fn thermometer() {
    let us = |us| Time::ZERO + Span::from_us(us);
    // A reset it answers, CC and BE, and a bit that is read; and power goes
    // while it holds the wire for the next.
    let mut inputs = vec![
        volts(Thermometer::GND, us(5), 0.0),
        volts(Thermometer::VDD, us(10), 5.0),
        volts(Thermometer::DQ, us(20), 5.0),
        volts(Thermometer::DQ, us(1_000), 0.0),
        volts(Thermometer::DQ, us(1_500), 5.0),
    ];
    for bit in 0..16 {
        let at = 2_000 + bit * 70;
        let held = if 0xbecc >> bit & 1 == 1 { 6 } else { 60 };
        inputs.push(volts(Thermometer::DQ, us(at), 0.0));
        inputs.push(volts(Thermometer::DQ, us(at + held), 5.0));
    }
    inputs.push(volts(Thermometer::DQ, us(4_000), 0.0));
    inputs.push(volts(Thermometer::DQ, us(4_030), 5.0));
    inputs.push(volts(Thermometer::DQ, us(4_070), 0.0));
    inputs.push(volts(Thermometer::VDD, us(4_080), 0.0));
    inputs.push(volts(Thermometer::VDD, us(5_000), 5.0));
    let scenario = Scenario {
        length: Span::from_ms(8),
        inputs,
    };
    let make = || Box::new(Thermometer::new(Dial::new(21.0), 0)) as Box<_>;
    check(make, &scenario).unwrap();
}

#[test]
fn strip() {
    let ns = |ns| Time::ZERO + Span::from_ns(ns);
    // It is fed; a color and a half come, a 1 and then a 0 over and over;
    // the wire rests and it shows; more comes, and power goes in the middle.
    let mut inputs = vec![
        volts(Strip::GND, ns(5), 0.0),
        volts(Strip::VCC, ns(10), 5.0),
        volts(Strip::DIN, ns(20), 0.0),
    ];
    for start in [1_000, 200_000] {
        for bit in 0..36 {
            let rises = start + bit * 1_250;
            let high = if bit % 2 == 0 { 800 } else { 400 };
            inputs.push(volts(Strip::DIN, ns(rises), 5.0));
            inputs.push(volts(Strip::DIN, ns(rises + high), 0.0));
        }
    }
    inputs.push(volts(Strip::VCC, ns(600_000), 0.0));
    inputs.push(volts(Strip::VCC, ns(700_000), 5.0));
    inputs.sort_by_key(|(at, _)| *at);
    // It has no output to compare, only what it shows: the same however
    // time is cut up, at each of these moments.
    let moments = [100_000, 300_000, 650_000, 1_000_000].map(ns);
    let seen = |slice: Span| {
        let pixels = eight_lights();
        let mut strip = Strip::new(&pixels);
        let (mut out, mut now, mut all) = (Vec::new(), Time::ZERO, Vec::new());
        let mut inputs = inputs.iter().peekable();
        for moment in moments {
            while now < moment {
                let next = inputs.peek().map_or(moment, |(at, _)| *at);
                now = (now + slice).min(next).min(moment);
                strip.advance(now, &mut out).unwrap();
                while let Some((_, input)) = inputs.next_if(|(at, _)| *at == now) {
                    strip.apply(now, *input).unwrap();
                }
            }
            all.push((pixels.colors(), pixels.shows()));
        }
        assert_eq!(out.len(), 0);
        all
    };
    let whole = seen(Span::from_ms(1));
    let first = [0xaa; 3];
    assert_eq!((whole[0].0[0], whole[0].1), (first, 1));
    assert_eq!((whole[1].0[0], whole[1].1), (first, 2));
    assert_eq!(whole[2], (vec![[0; 3]; 8], 0));
    assert_eq!(whole[3], (vec![[0; 3]; 8], 0));
    for slice in [Span::from_us(7), Span::from_ns(333)] {
        assert_eq!(seen(slice), whole);
    }
    let pixels = eight_lights();
    goes_back(|| Box::new(Strip::new(&pixels)), &inputs);
}

#[test]
fn mpu6050() {
    const ADDRESS: u8 = 0x68;
    let [vcc, gnd, scl, sda] = [0, 1, 2, 3].map(PinId);
    let us = |us| Time::ZERO + Span::from_us(us);
    let mut script = wires::Script::default();
    script.wait(Span::from_ms(2));
    // Awake, with a sample each millisecond that INT tells of, and read.
    for told in [[0x6b, 0x00], [0x1a, 0x03], [0x1c, 0x01], [0x38, 0x41]] {
        script.write(ADDRESS, &told);
    }
    script.wait(Span::from_ms(5));
    script.write(ADDRESS, &[0x3a]);
    script.read(ADDRESS, 15);
    // Until it is read; then power goes.
    script.write(ADDRESS, &[0x37, 0xa0]);
    script.wait(Span::from_ms(2));
    let cut = script.at + Span::from_ms(1);
    script.wait(Span::from_ms(20));
    script.write(ADDRESS, &[0x75]);
    script.read(ADDRESS, 1);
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
    let make = || Box::new(Coded::new("mpu6050", &[("roll", Dial::new(30.0))])) as Box<_>;
    check(make, &scenario).unwrap();
}

#[test]
fn infrared() {
    let [gnd, vcc] = [1, 2].map(PinId);
    let scenario = Scenario {
        length: Span::from_ms(400),
        inputs: vec![
            volts(gnd, at_ms(0), 0.0),
            volts(vcc, at_ms(1), 5.0),
            volts(vcc, at_ms(150), 0.0),
            volts(vcc, at_ms(160), 5.0),
        ],
    };
    let make = || Box::new(Coded::new("infrared", &[]).holding("infrared", "5")) as Box<_>;
    check(make, &scenario).unwrap();
}

/// The displays in colours, whose first seven legs are in the same places.
fn tft(kind: &'static str) {
    let mut inputs = vec![
        volts(Tft::CS, at_ms(0), 3.3),
        volts(Tft::VCC, at_ms(1), 5.0),
        volts(Tft::RESET, at_ms(2), 3.3),
    ];
    // Awake, and a colour in its first dot.
    let mut at = at_ms(130);
    for (data, byte) in [(0.0, 0x11), (0.0, 0x2c), (3.3, 0xf8)] {
        at = at + Span::from_ms(6);
        inputs.push(volts(Tft::A0, at, data));
        inputs.push(volts(Tft::CS, at, 0.0));
        for bit in (0..8).rev() {
            let high = if byte >> bit & 1 == 1 { 3.3 } else { 0.0 };
            inputs.push(volts(Tft::SDA, at, high));
            at = at + Span::from_ns(62);
            inputs.push(volts(Tft::SCK, at, 3.3));
            at = at + Span::from_ns(63);
            inputs.push(volts(Tft::SCK, at, 0.0));
        }
        inputs.push(volts(Tft::CS, at, 3.3));
    }
    goes_back(|| Box::new(Coded::new(kind, &[])), &inputs);
}

#[test]
fn st7735() {
    tft("st7735");
}

#[test]
fn ili9341() {
    tft("ili9341");
}
