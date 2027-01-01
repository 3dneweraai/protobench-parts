//! The motion sensor in a hand that tilts it, register by register, as a
//! master on its bus reads it.

use behaviour::{Coded, Dial};
use protobench_contracts::{
    Drive, Engine, EngineError, Input, Output, PinId, Span, Stop, Time, Volt,
};

const VCC: PinId = PinId(0);
const SCL: PinId = PinId(2);
const SDA: PinId = PinId(3);
const INT: PinId = PinId(7);
const ADDRESS: u8 = 0x68;
const SAMPLES: u8 = 0x3b;
const SETTINGS: [&str; 7] = [
    "roll", "pitch", "yaw", "push_x", "push_y", "push_z", "celsius",
];
/// How fast a hand turns it, in degrees a second.
const HAND: f64 = 180.0;
/// A quarter of a bit: what the master does takes next to no time.
const QUARTER: Span = Span::from_ns(250);

fn ms(ms: u64) -> Time {
    Time::ZERO + Span::from_ms(ms)
}

/// The sensor alone on a bus, its master, and the hand.
struct Desk {
    sensor: Coded,
    hand: [Dial; 7],
    at: Time,
    /// Whether each of the two holds SDA low.
    master: bool,
    device: bool,
    /// When INT moved, and whether it is high from there.
    rang: Vec<(Time, bool)>,
}

impl Desk {
    /// One fed from the start, held so.
    fn new(held: &[(&str, f64)]) -> Self {
        let hand = SETTINGS.map(|name| {
            let at = held.iter().find(|(held, _)| *held == name);
            Dial::new(at.map_or(0.0, |(_, at)| *at))
        });
        let dials: Vec<_> = SETTINGS.into_iter().zip(hand.iter().cloned()).collect();
        let mut desk = Self {
            sensor: Coded::new("mpu6050", &dials),
            hand,
            at: Time::ZERO,
            master: false,
            device: false,
            rang: Vec::new(),
        };
        for pin in [SDA, SCL, VCC] {
            desk.set(pin, 5.0).unwrap();
        }
        desk
    }

    /// One that a sketch woke, with its filter on: a sample each millisecond.
    fn awake(held: &[(&str, f64)]) -> Self {
        let mut desk = Self::new(held);
        desk.write(&[0x6b, 0x00]).unwrap();
        desk.write(&[0x1a, 0x03]).unwrap();
        desk
    }

    fn hand(&self, name: &str, to: f64) {
        let which = SETTINGS.iter().position(|known| *known == name).unwrap();
        self.hand[which].set(to);
    }

    fn set(&mut self, pin: PinId, volts: f64) -> Result<(), EngineError> {
        let voltage = Some(Volt(volts));
        self.sensor.apply(self.at, Input::Pin { pin, voltage })
    }

    fn sda(&mut self) -> Result<(), EngineError> {
        let is_low = self.master || self.device;
        self.set(SDA, if is_low { 0.0 } else { 5.0 })
    }

    /// Time passes, and what the sensor does to its wires is there at once.
    fn until(&mut self, to: Time) -> Result<(), EngineError> {
        loop {
            let mut out = Vec::new();
            let stop = self.sensor.advance(to.max(self.at), &mut out)?;
            self.at = self.sensor.now();
            for output in out {
                let Output::Drive { pin, drive } = output else {
                    continue;
                };
                if pin == SDA {
                    self.device = drive != Drive::HighZ;
                    self.sda()?;
                } else {
                    assert_eq!(pin, INT);
                    let volts = match drive {
                        Drive::Source { voltage, .. } => voltage.0,
                        Drive::HighZ => panic!("INT is let go"),
                    };
                    assert!(volts.abs() < 1e-9 || (volts - 3.3).abs() < 1e-9, "{volts}");
                    self.rang.push((self.at, volts > 1.0));
                }
            }
            if stop == Stop::Deadline {
                return Ok(());
            }
        }
    }

    fn wait(&mut self) -> Result<(), EngineError> {
        self.until(self.at + QUARTER)
    }

    /// One bit, which ends as the clock falls. Answers what was on SDA.
    fn bit(&mut self, is_low: bool) -> Result<bool, EngineError> {
        // The sensor moves SDA 300 ns after the clock fell.
        self.wait()?;
        self.master = is_low;
        self.sda()?;
        self.wait()?;
        self.set(SCL, 5.0)?;
        self.wait()?;
        self.wait()?;
        let is_high = !(self.master || self.device);
        self.set(SCL, 0.0)?;
        Ok(is_high)
    }

    fn begin(&mut self) -> Result<(), EngineError> {
        self.master = true;
        self.sda()?;
        self.wait()?;
        self.set(SCL, 0.0)
    }

    fn end(&mut self) -> Result<(), EngineError> {
        self.bit(true)?;
        self.set(SCL, 5.0)?;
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

    fn write(&mut self, bytes: &[u8]) -> Result<(), EngineError> {
        self.begin()?;
        assert!(self.send(ADDRESS << 1)?);
        for byte in bytes {
            assert!(self.send(*byte)?);
        }
        self.end()
    }

    fn read<const N: usize>(&mut self, register: u8) -> [u8; N] {
        self.write(&[register]).unwrap();
        self.begin().unwrap();
        assert!(self.send(ADDRESS << 1 | 1).unwrap());
        let bytes = std::array::from_fn(|n| {
            let byte = (0..8).fold(0, |byte, _| byte << 1 | u8::from(self.bit(false).unwrap()));
            // Low is the master asking for another.
            self.bit(n + 1 < N).unwrap();
            byte
        });
        self.end().unwrap();
        bytes
    }

    /// The seven numbers: the force, how warm it is, and the turning.
    fn samples(&mut self) -> [i16; 7] {
        let bytes: [u8; 14] = self.read(SAMPLES);
        std::array::from_fn(|n| i16::from_be_bytes([bytes[2 * n], bytes[2 * n + 1]]))
    }
}

/// What everybody forgets once.
#[test]
fn asleep_as_it_starts_it_says_zeros_until_it_is_woken() {
    let mut desk = Desk::new(&[("celsius", 25.0)]);
    desk.until(ms(50)).unwrap();
    assert_eq!(desk.read(0x75), [0x68]);
    assert_eq!(desk.read(0x6b), [0x40]);
    assert_eq!(desk.samples(), [0; 7]);
    desk.write(&[0x6b, 0x00]).unwrap();
    desk.until(ms(60)).unwrap();
    let flat = [0, 0, 16_384, -3_920, 0, 0, 0];
    assert_eq!(desk.samples(), flat);
    // Told to begin again, it sleeps again. And so does one whose power went.
    desk.write(&[0x6b, 0x80]).unwrap();
    assert_eq!(desk.samples(), [0; 7]);
    desk.write(&[0x6b, 0x00]).unwrap();
    desk.until(ms(70)).unwrap();
    assert_eq!(desk.samples(), flat);
    for volts in [0.0, 5.0] {
        desk.set(VCC, volts).unwrap();
    }
    assert_eq!(desk.samples(), [0; 7]);
    // Two registers, and the samples five times.
    let asked = desk.sensor.works().asked().unwrap();
    assert_eq!(asked.answered(), 7);
}

/// The two sums of every tutorial give the angle it is held at.
#[test]
fn it_feels_its_weight_where_it_is_tilted() {
    for [roll, pitch] in [[30.0, 0.0], [0.0, -20.0], [60.0, 45.0]] {
        let mut desk = Desk::awake(&[("roll", roll), ("pitch", pitch)]);
        desk.until(ms(5)).unwrap();
        let [x, y, z, ..] = desk.samples().map(f64::from);
        let told = [y.atan2(z), (-x).atan2(y.hypot(z))].map(f64::to_degrees);
        assert!((told[0] - roll).abs() < 0.02, "{told:?}");
        assert!((told[1] - pitch).abs() < 0.02, "{told:?}");
    }
}

/// What a sketch adds up from the turning is the angle it ends at.
#[test]
fn it_turns_as_fast_as_a_hand_and_says_so_meanwhile() {
    let mut desk = Desk::awake(&[]);
    desk.until(ms(10)).unwrap();
    assert_eq!(desk.samples()[4..], [0; 3]);
    desk.hand("roll", 90.0);
    let mut angle = 0.0;
    for at in 11..=600 {
        desk.until(ms(at)).unwrap();
        let [.., x, y, z] = desk.samples();
        assert_eq!((y, z), (0, 0));
        angle += f64::from(x) / 131.072 * 0.001;
        // Half way.
        if at == 260 {
            assert!((f64::from(x) / 131.072 - HAND).abs() < 0.1);
            assert!((angle - 45.0).abs() < 0.5, "{angle}");
        }
    }
    assert!((angle - 90.0).abs() < 0.2, "{angle}");
    // Turned on a table while it is on its side, it is another axis that
    // feels it.
    desk.hand("yaw", 90.0);
    desk.until(ms(700)).unwrap();
    let [.., x, y, z] = desk.samples();
    assert_eq!((x, z), (0, 0));
    assert!((f64::from(y) / 131.072 - HAND).abs() < 0.1);
}

#[test]
fn its_scales_are_what_it_is_told_and_have_an_end() {
    let mut desk = Desk::awake(&[("push_x", 3.0)]);
    desk.until(ms(5)).unwrap();
    assert_eq!(desk.samples()[..3], [i16::MAX, 0, 16_384]);
    desk.write(&[0x1c, 0x10]).unwrap();
    desk.until(ms(10)).unwrap();
    assert_eq!(desk.samples()[..3], [12_288, 0, 4_096]);
    // What a sketch found it to be out by is added: here a tenth of a g.
    desk.write(&[0x06, 0x01, 0x9a]).unwrap();
    desk.until(ms(15)).unwrap();
    assert_eq!(desk.samples()[0], 12_698);
    // One that rests keeps the last it felt.
    desk.write(&[0x6c, 0x20]).unwrap();
    desk.hand("push_x", 0.0);
    desk.hand("push_y", 1.0);
    desk.until(ms(20)).unwrap();
    assert_eq!(desk.samples()[..2], [12_698, 4_096]);
}

/// As the example of its library that waits for a movement sets it up.
#[test]
fn it_tells_of_a_movement_until_it_is_read() {
    let mut desk = Desk::awake(&[]);
    for told in [
        [0x1c, 0x04],
        [0x1f, 10],
        [0x20, 20],
        [0x37, 0x20],
        [0x38, 0x40],
    ] {
        desk.write(&told).unwrap();
    }
    // It has to get used to its weight first.
    desk.until(ms(3_000)).unwrap();
    desk.read::<1>(0x3a);
    desk.rang.clear();
    desk.until(ms(4_000)).unwrap();
    assert_eq!(desk.rang, []);
    desk.hand("push_z", 0.1);
    desk.until(ms(4_100)).unwrap();
    // Twenty milliseconds of it, and as much as a sample takes.
    let [(at, true)] = desk.rang[..] else {
        panic!("{:?}", desk.rang);
    };
    assert!((ms(4_019)..=ms(4_021)).contains(&at), "{at:?}");
    desk.hand("push_z", 0.0);
    desk.until(ms(6_000)).unwrap();
    assert_eq!(desk.rang.len(), 1);
    assert_ne!(desk.read::<1>(0x3a)[0] & 0x40, 0);
    assert!(!desk.rang.last().unwrap().1);
}

#[test]
fn it_tells_of_each_sample_with_a_pulse() {
    let mut desk = Desk::awake(&[]);
    desk.write(&[0x19, 9]).unwrap();
    desk.write(&[0x38, 0x01]).unwrap();
    desk.rang.clear();
    desk.until(ms(35)).unwrap();
    let [(up, true), (down, false), (next, true), ..] = desk.rang[..] else {
        panic!("{:?}", desk.rang);
    };
    assert_eq!(down - up, Span::from_us(50));
    assert_eq!(next - up, Span::from_ms(10));
    assert_eq!(desk.rang.len(), 6);
}

/// With nobody to tell of each, it works out as many as last a millisecond at
/// a time: a sketch that only reads it sees no other.
#[test]
fn with_no_filter_it_says_the_same_as_with_one() {
    let mut said = [Desk::awake(&[]), Desk::new(&[])].map(|mut desk| {
        desk.write(&[0x6b, 0x00]).unwrap();
        desk.hand("pitch", 30.0);
        desk.until(ms(100)).unwrap();
        desk.samples()
    });
    for one in &mut said {
        // Where it is on its way may be a millisecond apart.
        assert!((one[5] - 23_593).abs() < 3, "{one:?}");
        assert!((i32::from(one[0]) + 5_000).abs() < 150, "{one:?}");
    }
}

#[test]
fn asleep_but_for_a_moment_it_measures_only_then() {
    for (rate, every) in [(0x00, 800), (0x40, 200), (0x80, 50), (0xc0, 25)] {
        let mut desk = Desk::awake(&[]);
        desk.until(ms(10)).unwrap();
        desk.write(&[0x6c, rate]).unwrap();
        desk.write(&[0x6b, 0x20]).unwrap();
        let asleep = desk.at;
        desk.hand("push_x", 1.0);
        let pushed = |desk: &mut Desk| desk.read::<2>(SAMPLES) != [0, 0];
        desk.until(asleep + Span::from_ms(every - 2)).unwrap();
        assert!(!pushed(&mut desk), "{rate:#x}: before it wakes");
        desk.until(asleep + Span::from_ms(every + 2)).unwrap();
        assert!(pushed(&mut desk), "{rate:#x}: once it woke");
        // And each time again.
        desk.hand("push_x", 0.0);
        desk.until(asleep + Span::from_ms(2 * every - 2)).unwrap();
        assert!(pushed(&mut desk), "{rate:#x}: what it measured stays");
        desk.until(asleep + Span::from_ms(2 * every + 2)).unwrap();
        assert!(!pushed(&mut desk), "{rate:#x}: the second time");
    }
}

#[test]
fn what_it_does_not_do_stops_the_bench_and_says_what() {
    for (told, what) in [
        ([0x6d, 0x10], "motion processor"),
        ([0x23, 0x78], "queue"),
        ([0x6a, 0x40], "queue"),
        ([0x1b, 0xe0], "test itself"),
        ([0x25, 0x1e], "master of a bus"),
    ] {
        let refused = Desk::awake(&[]).write(&told);
        let why = format!("{refused:?}");
        assert!(refused.is_err() && why.contains(what), "{why}");
    }
}

#[test]
fn a_state_is_gone_back_to_exactly() {
    let mut desk = Desk::awake(&[("pitch", 40.0)]);
    desk.hand("pitch", -40.0);
    desk.until(ms(100)).unwrap();
    let mut kept = Vec::new();
    desk.sensor.snapshot(&mut kept).unwrap();
    let was = desk.at;
    desk.until(ms(200)).unwrap();
    let once = desk.samples();
    desk.hand("pitch", 10.0);
    desk.until(ms(900)).unwrap();
    assert_ne!(desk.samples(), once);
    desk.hand("pitch", -40.0);
    desk.until(ms(901)).unwrap();
    desk.sensor.rewind(&mut &kept[..]).unwrap();
    desk.at = was;
    desk.until(ms(200)).unwrap();
    assert_eq!(desk.samples(), once);
}
