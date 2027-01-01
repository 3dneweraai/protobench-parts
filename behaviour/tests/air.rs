//! The sensors of temperature and humidity, hold by hold of their wire.

use behaviour::{Coded, Dht, Dial};
use protobench_contracts::{Drive, Engine, Input, Output, PinId, Span, Stop, Time, Volt};
use protobench_parts::Asked;

fn us(us: u64) -> Time {
    Time::ZERO + Span::from_us(us)
}

fn pin(dht: &mut Coded, pin: PinId, at: Time, volts: f64) {
    let voltage = Some(Volt(volts));
    dht.apply(at, Input::Pin { pin, voltage }).unwrap();
}

/// A sensor fed from the start, with its wire pulled up.
fn fed(id: &str, celsius: f64, percent: f64) -> (Coded, Dial, Dial) {
    let (warm, damp) = (Dial::new(celsius), Dial::new(percent));
    let mut dht = Dht::new(id, warm.clone(), damp.clone());
    pin(&mut dht, Dht::GND, us(0), 0.0);
    pin(&mut dht, Dht::VCC, us(0), 5.0);
    pin(&mut dht, Dht::DATA, us(0), 5.0);
    (dht, warm, damp)
}

/// Holds the wire low from `from` for `held`, and tells when the sensor
/// pulled the wire low and let it go after that, until `until`. The wire
/// follows the sensor, as it does with a resistor that pulls it up.
fn ask(dht: &mut Coded, from: Time, held: Span, until: Time) -> Vec<(Time, bool)> {
    pin(dht, Dht::DATA, from, 0.0);
    pin(dht, Dht::DATA, from + held, 5.0);
    let mut moves = Vec::new();
    let mut out = Vec::new();
    while dht.advance(until, &mut out).unwrap() == Stop::Output {
        let Some(Output::Drive { pin: which, drive }) = out.pop() else {
            panic!("an output");
        };
        assert_eq!(which, Dht::DATA);
        let low = match drive {
            Drive::HighZ => false,
            Drive::Source {
                voltage,
                resistance,
            } => {
                assert!(voltage.0 == 0.0 && resistance.0 <= 200.0, "{drive:?}");
                true
            }
        };
        let at = dht.now();
        moves.push((at, low));
        pin(dht, Dht::DATA, at, if low { 0.0 } else { 5.0 });
    }
    moves
}

/// The bytes of an answer, read as whoever asks reads them: a bit is a
/// one when the wire stays high for more than 50 µs.
fn read(moves: &[(Time, bool)]) -> Vec<u8> {
    // From the fourth on: it lets go, and pulls again when the bit is over.
    let (pairs, _) = moves.get(3..).unwrap_or_default().as_chunks::<2>();
    let highs = pairs.iter().map(|[up, down]| down.0 - up.0);
    let bits = highs
        .take(40)
        .map(|high| u8::from(high > Span::from_us(50)));
    let bits: Vec<u8> = bits.collect();
    let (bytes, _) = bits.as_chunks::<8>();
    let byte = |bits: &[u8; 8]| bits.iter().fold(0, |b, bit| b << 1 | bit);
    bytes.iter().map(byte).collect()
}

/// What a sensor of a sort tells of air so warm and so damp.
fn bytes(id: &str, celsius: f64, percent: f64) -> Vec<u8> {
    let (mut dht, ..) = fed(id, celsius, percent);
    let from = us(1_500_000);
    read(&ask(
        &mut dht,
        from,
        Span::from_ms(18),
        from + Span::from_ms(30),
    ))
}

/// How it was asked, as far as it goes.
fn asked(dht: &Coded) -> Asked {
    dht.works().asked().unwrap().clone()
}

#[test]
fn the_bytes_are_those_of_the_datasheets() {
    // The example of the DHT22's: 65.2 % and 35.1 °C, with 0xEE as the sum.
    let told = bytes("dht22", 35.1, 65.2);
    assert_eq!(told, [0x02, 0x8c, 0x01, 0x5f, 0xee]);
    // Below zero the top bit says so: -10.1 °C.
    assert_eq!(bytes("dht22", -10.1, 40.0)[2..4], [0x80, 0x65]);
    assert_eq!(bytes("dht22", -0.04, 40.0)[2..4], [0x00, 0x00]);
    // The DHT11 tells whole numbers, each in a byte, and tenths of zero.
    assert_eq!(bytes("dht11", 24.4, 39.6), [40, 0, 24, 0, 64]);
}

#[test]
fn past_what_it_measures_it_tells_the_end_of_it() {
    assert_eq!(bytes("dht11", -5.0, 5.0), [20, 0, 0, 0, 20]);
    assert_eq!(bytes("dht11", 80.0, 100.0), [90, 0, 50, 0, 140]);
    let coldest = bytes("dht22", -60.0, 120.0);
    assert_eq!(coldest[..4], [0x03, 0xe8, 0x81, 0x90]);
}

#[test]
fn an_answer_has_the_times_of_the_datasheet() {
    let (mut dht, ..) = fed("dht11", 24.0, 40.0);
    let from = us(1_500_000);
    let moves = ask(&mut dht, from, Span::from_ms(18), from + Span::from_ms(30));
    // Low twice for itself and for each of 40 bits, and let go as often.
    assert_eq!(moves.len(), 2 * (1 + 40 + 1));
    let let_go = from + Span::from_ms(18);
    let after = |n: usize| (moves[n].0 - let_go, moves[n].1);
    assert_eq!(after(0), (Span::from_us(30), true));
    assert_eq!(after(1), (Span::from_us(110), false));
    assert_eq!(after(2), (Span::from_us(190), true));
    // The first bit of 40 is a zero: 50 µs low, 27 µs high.
    assert_eq!(after(3), (Span::from_us(240), false));
    assert_eq!(after(4), (Span::from_us(267), true));
    // The third is a one, as 40 is 0b0010_1000: 70 µs high.
    assert_eq!(moves[8].0 - moves[7].0, Span::from_us(70));
    assert_eq!(moves[7].0 - moves[6].0, Span::from_us(50));
    // After the last bit it holds for 50 µs more, and the wire is free.
    let last = moves.len() - 1;
    assert_eq!(moves[last].0 - moves[last - 1].0, Span::from_us(50));
    assert!(!moves[last].1);
    assert_eq!(read(&moves), [40, 0, 24, 0, 64]);
    assert_eq!(dht.next_event(), None);
}

#[test]
fn it_answers_only_one_who_holds_the_wire_long_enough() {
    for (id, short, long) in [
        ("dht11", Span::from_us(17_900), Span::from_ms(18)),
        ("dht22", Span::from_us(700), Span::from_us(800)),
    ] {
        let (mut dht, ..) = fed(id, 21.5, 55.5);
        let asked = asked(&dht);
        let from = us(1_500_000);
        let end = from + Span::from_ms(40);
        assert_eq!(ask(&mut dht, from, short, end), [], "{id}");
        assert_eq!((asked.answered(), asked.too_short()), (0, 1));
        let moves = ask(&mut dht, end, long, end + Span::from_ms(40));
        assert_eq!(read(&moves).len(), 5, "{id}");
        // Its own holds were not taken for questions.
        assert_eq!((asked.answered(), asked.too_short()), (1, 1));
    }
}

#[test]
fn it_does_not_answer_in_its_first_second() {
    let (mut dht, ..) = fed("dht22", 21.5, 55.5);
    let held = Span::from_ms(1);
    let early = us(900_000);
    assert_eq!(ask(&mut dht, early, held, early + Span::from_ms(20)), []);
    assert_eq!(asked(&dht).too_soon(), 1);
    let moves = ask(&mut dht, us(1_000_000), held, us(1_020_000));
    assert_eq!(read(&moves), bytes("dht22", 21.5, 55.5));
}

#[test]
fn asked_sooner_than_it_measures_it_says_the_same_again() {
    let (mut dht, warm, _) = fed("dht22", 20.0, 50.0);
    let held = Span::from_ms(1);
    let mut told = |at: u64| {
        let at = us(at);
        read(&ask(&mut dht, at, held, at + Span::from_ms(20)))
    };
    assert_eq!(told(1_000_000), bytes("dht22", 20.0, 50.0));
    warm.set(30.0);
    assert_eq!(told(2_500_000), bytes("dht22", 20.0, 50.0));
    assert_eq!(told(3_100_000), bytes("dht22", 30.0, 50.0));
}

#[test]
fn with_power_gone_it_lets_go_of_the_wire_and_forgets() {
    let (mut dht, ..) = fed("dht11", 24.0, 40.0);
    let from = us(1_500_000);
    // Stopped in the middle of its answer, while it holds the wire.
    let moves = ask(
        &mut dht,
        from,
        Span::from_ms(18),
        from + Span::from_us(18_050),
    );
    assert_eq!(moves.last().map(|m| m.1), Some(true));
    pin(&mut dht, Dht::VCC, from + Span::from_us(18_060), 0.0);
    let mut out = Vec::new();
    let end = from + Span::from_ms(30);
    assert_eq!(dht.advance(end, &mut out).unwrap(), Stop::Output);
    let drive = Drive::HighZ;
    assert_eq!(
        out,
        [Output::Drive {
            pin: Dht::DATA,
            drive
        }]
    );
    assert_eq!(dht.advance(end, &mut out).unwrap(), Stop::Deadline);
    // Fed again, it is as new: it has its second to wake.
    pin(&mut dht, Dht::VCC, end, 5.0);
    pin(&mut dht, Dht::DATA, end, 5.0);
    let soon = end + Span::from_ms(500);
    assert_eq!(
        ask(&mut dht, soon, Span::from_ms(18), soon + Span::from_ms(30)),
        []
    );
}
