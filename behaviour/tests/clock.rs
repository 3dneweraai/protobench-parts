//! The two clocks, byte by byte, as a master on their bus reads and sets them.

use behaviour::{Clock, Coded};
use protobench_contracts::{
    Drive, Engine, EngineError, Input, Output, PinId, Span, Stop, Time, Volt,
};
use protobench_library::date;

/// Ten to midnight of a day that ends a February of 29 days.
const START: &str = "2028-02-29T23:59:50";

/// A quarter of a bit: the master is as quick as the chip allows, so that what
/// it does takes next to no time.
const QUARTER: Span = Span::from_ns(250);
/// Bits before the one a master calls with is over, to read: the write of
/// where from, which is its address and the register, each with its answer, and
/// the address again. With a START and a STOP, which take less than a bit each
/// and an answer's worth of room.
const LEAD: Span = Span::from_us(40);

fn ms(ms: u64) -> Time {
    Time::ZERO + Span::from_ms(ms)
}

fn us(us: u64) -> Time {
    Time::ZERO + Span::from_us(us)
}

/// Seconds since 2000.
fn start() -> f64 {
    date::read(START).unwrap()
}

/// A chip alone on a bus, and its master.
struct Bus {
    clock: Coded,
    at: Time,
    /// Whether each of the two holds SDA low.
    master: bool,
    device: bool,
    /// When SQW moved, and whether it is pulled low from there.
    moved: Vec<(Time, bool)>,
}

impl Bus {
    /// A chip on a bus, fed from the start.
    fn powered(id: &str, time: f64, battery: bool) -> Self {
        let mut bus = Self::new(Clock::new(id, time, battery));
        bus.power(true);
        bus
    }

    fn new(clock: Coded) -> Self {
        let mut bus = Self {
            clock,
            at: Time::ZERO,
            master: false,
            device: false,
            moved: Vec::new(),
        };
        for pin in [Clock::SDA, Clock::SCL] {
            bus.set(pin, 5.0).unwrap();
        }
        bus
    }

    fn set(&mut self, pin: PinId, volts: f64) -> Result<(), EngineError> {
        let voltage = Some(Volt(volts));
        self.clock.apply(self.at, Input::Pin { pin, voltage })
    }

    fn power(&mut self, is_on: bool) {
        self.set(Clock::VCC, if is_on { 5.0 } else { 0.0 }).unwrap();
        self.until(self.at).unwrap();
    }

    fn sda(&mut self) -> Result<(), EngineError> {
        let is_low = self.master || self.device;
        self.set(Clock::SDA, if is_low { 0.0 } else { 5.0 })
    }

    /// Time passes, and what the chip does to its wires is there at once.
    fn until(&mut self, to: Time) -> Result<(), EngineError> {
        assert!(to >= self.at, "{to:?} is over by {:?}", self.at);
        loop {
            let mut out = Vec::new();
            let stop = self.clock.advance(to, &mut out)?;
            self.at = self.clock.now();
            for output in out {
                let Output::Drive { pin, drive } = output else {
                    continue;
                };
                let is_low = drive != Drive::HighZ;
                if pin == Clock::SQW {
                    self.moved.push((self.at, is_low));
                } else if pin == Clock::SDA {
                    self.device = is_low;
                    self.sda()?;
                } else {
                    panic!("it moved {pin:?}");
                }
            }
            if stop == Stop::Deadline {
                return Ok(());
            }
        }
    }

    fn wait(&mut self, quarters: u64) -> Result<(), EngineError> {
        self.until(self.at + Span::from_ps(QUARTER.as_ps() * quarters))
    }

    /// One bit, which ends as the clock falls. Answers what was on SDA.
    fn bit(&mut self, is_low: bool) -> Result<bool, EngineError> {
        // The chip moves SDA 300 ns after the clock fell.
        self.wait(1)?;
        self.master = is_low;
        self.sda()?;
        self.wait(1)?;
        self.set(Clock::SCL, 5.0)?;
        self.wait(2)?;
        let is_high = !(self.master || self.device);
        self.set(Clock::SCL, 0.0)?;
        Ok(is_high)
    }

    fn begin(&mut self) -> Result<(), EngineError> {
        self.master = true;
        self.sda()?;
        self.wait(1)?;
        self.set(Clock::SCL, 0.0)
    }

    fn end(&mut self) -> Result<(), EngineError> {
        self.wait(1)?;
        self.master = true;
        self.sda()?;
        self.wait(1)?;
        self.set(Clock::SCL, 5.0)?;
        self.wait(1)?;
        self.master = false;
        self.sda()?;
        self.wait(1)
    }

    /// The eight bits of a byte: the last one falls as it returns.
    fn eight(&mut self, byte: u8) -> Result<(), EngineError> {
        for bit in (0..8).rev() {
            self.bit(byte >> bit & 1 == 0)?;
        }
        Ok(())
    }

    /// Whether the chip answered.
    fn answer(&mut self) -> Result<bool, EngineError> {
        Ok(!self.bit(false)?)
    }

    fn send(&mut self, byte: u8) -> Result<(), EngineError> {
        self.eight(byte)?;
        assert!(self.answer()?, "{byte:#04x}");
        Ok(())
    }

    fn receive(&mut self) -> Result<u8, EngineError> {
        let mut byte = 0;
        for _ in 0..8 {
            byte = byte << 1 | u8::from(self.bit(false)?);
        }
        Ok(byte)
    }

    /// Goes to a bit before `at`, by as many bits as come before what has to
    /// be there, or stays where it is if that is over.
    fn ahead(&mut self, at: Time, quarters: u64) -> Result<(), EngineError> {
        let ahead = Span::from_ps(QUARTER.as_ps() * quarters);
        if self.at + ahead < at {
            self.until(Time::from_ps(at.as_ps() - ahead.as_ps()))?;
        }
        Ok(())
    }

    /// Writes from a register on. The first byte is there at `at`, or as soon
    /// after as there is time for.
    fn write(&mut self, at: Time, register: u8, bytes: &[u8]) -> Result<(), EngineError> {
        // A START, the address and the register with their answers, and a byte.
        self.ahead(at, 1 + 4 * 26)?;
        self.begin()?;
        self.send(Clock::ADDRESS << 1)?;
        self.send(register)?;
        for byte in bytes {
            self.send(*byte)?;
        }
        self.end()
    }

    /// Reads from a register on. It is called at `at`, or as soon after as
    /// there is time for.
    fn read<const N: usize>(&mut self, at: Time, register: u8) -> [u8; N] {
        self.call(at, register);
        assert!(self.answer().unwrap());
        let bytes = std::array::from_fn(|n| {
            let byte = self.receive().unwrap();
            // Low is the master asking for another byte.
            self.bit(n + 1 < N).unwrap();
            byte
        });
        self.end().unwrap();
        bytes
    }

    /// Calls it to read from a register on, at `at`.
    fn call(&mut self, at: Time, register: u8) {
        // A START, the address, the register and a STOP, and a START and the
        // address again.
        self.ahead(at, 1 + 4 * 18 + 4 + 1 + 4 * 8).unwrap();
        let first = self.at;
        self.begin().unwrap();
        self.send(Clock::ADDRESS << 1).unwrap();
        self.send(register).unwrap();
        self.end().unwrap();
        self.begin().unwrap();
        self.eight(Clock::ADDRESS << 1 | 1).unwrap();
        assert!(self.at == at || first + LEAD > at, "{:?}", self.at);
    }

    /// Whether it holds SQW low at `at`.
    fn pulls(&mut self, at: Time) -> bool {
        self.until(at).unwrap();
        self.moved.last().is_some_and(|(_, is_low)| *is_low)
    }

    /// A hand sets it: the time, its battery, and how warm it is.
    fn hand(&mut self, settings: &[(&'static str, f64)]) {
        self.clock.works_mut().set(settings).unwrap();
    }

    /// The time a hand sees on it, to the second.
    fn shown(&self) -> Option<String> {
        self.clock.works().clock().unwrap().shown().map(date::told)
    }

    fn status(&mut self, at: Time) -> u8 {
        self.read::<1>(at, 0x0f)[0]
    }

    fn is_stopped(&mut self, at: Time) -> bool {
        self.status(at) & 0x80 != 0
    }
}

/// A chip that was set, with its battery in.
fn powered(id: &str) -> Bus {
    Bus::powered(id, start(), true)
}

#[test]
fn it_counts_through_midnight_and_the_end_of_a_leap_february() {
    let mut bus = powered("ds3231");
    let before = bus.read(ms(9_999), 0);
    assert_eq!(before, [0x59, 0x59, 0x23, 2, 0x29, 0x02, 0x28]);
    let after = bus.read(ms(10_000), 0);
    assert_eq!(bus.shown().unwrap(), "2028-03-01 00:00:00");
    assert_eq!(after, [0x00, 0x00, 0x00, 3, 0x01, 0x03, 0x28]);
    // Looked at from outside it is the same.
    bus.until(ms(12_500)).unwrap();
    assert_eq!(bus.shown().unwrap(), "2028-03-01 00:00:02");
}

#[test]
fn what_is_set_is_what_it_goes_on_from_and_the_second_begins_there() {
    for id in ["ds3231", "ds1307"] {
        let mut bus = powered(id);
        let to = [0x30, 0x15, 0x08, 5, 0x17, 0x11, 0x26];
        bus.write(ms(1_700), 0, &to).unwrap();
        assert_eq!(bus.read(ms(2_699), 0), to);
        assert_eq!(
            bus.read(ms(2_700), 0),
            [0x31, 0x15, 0x08, 5, 0x17, 0x11, 0x26]
        );
    }
}

/// A second that passes while it is read does not mix two times.
#[test]
fn a_time_is_read_as_it_was_when_the_master_called() {
    let mut bus = powered("ds3231");
    bus.call(ms(9_999), 0);
    assert!(bus.answer().unwrap());
    let seconds = bus.receive().unwrap();
    // It is midnight before the master asks for the next.
    bus.until(ms(10_001)).unwrap();
    bus.bit(true).unwrap();
    let minutes = bus.receive().unwrap();
    assert_eq!((seconds, minutes), (0x59, 0x59));
}

#[test]
fn it_tells_the_hours_up_to_12_when_it_is_set_so() {
    let mut bus = powered("ds1307");
    // 11 at night, and a second to midnight; then 12 of the morning is 0.
    bus.write(ms(1), 0, &[0x59, 0x59, 0x40 | 0x20 | 0x11])
        .unwrap();
    let [.., hour] = bus.read::<3>(ms(1_001), 0);
    assert_eq!(hour, 0x40 | 0x12);
    bus.write(ms(1_002), 0, &[0x59, 0x59, 0x40 | 0x11]).unwrap();
    let [.., hour] = bus.read::<3>(ms(2_002), 0);
    assert_eq!(hour, 0x40 | 0x20 | 0x12);
}

#[test]
fn with_its_battery_it_goes_on_and_without_it_forgets_and_says_so() {
    let mut bus = powered("ds3231");
    assert!(!bus.is_stopped(ms(0)));
    bus.until(ms(1_000)).unwrap();
    bus.power(false);
    bus.until(ms(5_000)).unwrap();
    bus.power(true);
    assert!(!bus.is_stopped(ms(5_000)));
    assert_eq!(bus.read(ms(5_001), 0), [0x55_u8]);

    bus.hand(&[("time", start()), ("battery", 0.0), ("celsius", 25.0)]);
    bus.until(ms(6_000)).unwrap();
    bus.power(false);
    bus.until(ms(9_000)).unwrap();
    bus.power(true);
    assert!(bus.is_stopped(ms(9_000)));
    // It counts from the first of January of 2000.
    assert_eq!(bus.read(ms(11_000), 0), [2, 0, 0, 1, 1, 1, 0]);
    // Until a program says otherwise: it cannot raise the flag, only put it out.
    bus.write(ms(11_001), 0x0f, &[0x00]).unwrap();
    assert!(!bus.is_stopped(ms(11_001)));
    bus.write(ms(11_002), 0x0f, &[0x80]).unwrap();
    assert!(!bus.is_stopped(ms(11_002)));
}

/// It is not there for who calls while the board does not feed it, and counts
/// all the same.
#[test]
fn on_its_battery_it_answers_nobody_and_goes_on() {
    for (id, least) in [("ds3231", 2.3), ("ds1307", 3.75)] {
        let mut bus = powered(id);
        bus.until(ms(100)).unwrap();
        // Another address is of somebody else.
        bus.begin().unwrap();
        bus.eight(0x57 << 1).unwrap();
        assert!(!bus.answer().unwrap(), "{id}");
        bus.end().unwrap();
        for (volts, answers) in [(0.0, false), (least, false), (least + 0.01, true)] {
            bus.set(Clock::VCC, volts).unwrap();
            // What pulls the wires up is fed by the same.
            for pin in [Clock::SDA, Clock::SCL] {
                bus.set(pin, 5.0).unwrap();
            }
            bus.begin().unwrap();
            bus.eight(Clock::ADDRESS << 1).unwrap();
            assert_eq!(bus.answer().unwrap(), answers, "{id} at {volts} V");
            bus.end().unwrap();
        }
        bus.power(false);
        bus.until(ms(5_500)).unwrap();
        assert_eq!(bus.shown().unwrap(), "2028-02-29 23:59:55", "{id}");
    }
}

#[test]
fn a_ds1307_never_set_stands_still_until_it_is_told_to_go() {
    let mut bus = Bus::powered("ds1307", 0.0, false);
    assert_eq!(bus.read(ms(5_000), 0), [0x80_u8]);
    assert_eq!(bus.shown(), None);
    bus.write(ms(5_001), 0, &[0x00]).unwrap();
    assert_eq!(bus.read(ms(8_001), 0), [0x03_u8]);
    // And its memory keeps what is written, around from its end.
    bus.write(ms(8_002), 0x08, &[0xde, 0xad]).unwrap();
    assert_eq!(bus.read(ms(8_003), 0x08), [0xde, 0xad]);
    let [_, seconds] = bus.read(ms(8_004), 0x3f);
    assert_eq!(seconds, 0x03);
}

/// Of a DS3231: every minute, and at one time of one day.
#[test]
fn an_alarm_pulls_its_pin_until_its_flag_is_put_out() {
    let mut bus = powered("ds3231");
    // The first at the fifth second, whatever the rest; its pin allowed.
    bus.write(ms(0), 0x07, &[0x05, 0x80, 0x80, 0x80]).unwrap();
    bus.write(ms(0), 0x0e, &[0b101]).unwrap();
    bus.until(ms(1)).unwrap();
    assert_eq!(bus.moved, []);
    // It asks to be woken as each second begins.
    for second in 1..=15 {
        assert_eq!(bus.clock.next_event(), Some(ms(second * 1_000)));
        assert!(!bus.pulls(Time::from_ps(ms(second * 1_000).as_ps() - 1)));
        assert_eq!(bus.pulls(ms(second * 1_000)), second == 15, "{second}");
    }
    assert_eq!(bus.moved, [(ms(15_000), true)]);
    bus.write(ms(15_100), 0x0f, &[0x00]).unwrap();
    assert!(!bus.pulls(ms(15_101)));
    assert_eq!(bus.status(ms(16_000)) & 0b11, 0);

    // The second one goes by the minute: at 00:01 of a Wednesday, the third.
    bus.write(ms(16_001), 0x0b, &[0x01, 0x00, 0x40 | 3])
        .unwrap();
    assert_eq!(bus.status(ms(69_999)) & 0b10, 0);
    assert_eq!(bus.status(ms(70_000)) & 0b10, 0b10);
}

#[test]
fn it_makes_a_square_wave_when_it_is_asked_for_one() {
    let mut bus = powered("ds3231");
    bus.write(ms(0), 0x0e, &[0x00]).unwrap();
    assert!(bus.pulls(us(499_999)) && !bus.pulls(us(500_001)) && bus.pulls(us(1_000_001)));
    // 1,024 a second.
    let mut bus = powered("ds3231");
    bus.write(ms(0), 0x0e, &[0x08]).unwrap();
    assert!(bus.pulls(us(480)) && !bus.pulls(us(490)) && bus.pulls(us(980)));
    // A DS1307 holds its pin where it is told while it makes none.
    for (control, low) in [(0x00, true), (0x80, false)] {
        let mut bus = powered("ds1307");
        bus.write(ms(0), 0x07, &[control]).unwrap();
        assert_eq!(bus.pulls(ms(700)), low);
    }
}

/// What a sketch counts with an interrupt.
#[test]
fn its_pin_moves_with_the_square_wave_and_with_the_alarm() {
    let mut bus = powered("ds3231");
    bus.write(ms(10), 0x0e, &[0x00]).unwrap();
    let told = bus.at;
    bus.until(ms(3_100)).unwrap();
    let moved = &bus.moved;
    assert!(moved[0].1 && moved[0].0 < told, "{moved:?}");
    let sides = [(500, false), (1_000, true), (1_500, false), (2_000, true)];
    let sides = sides.map(|(at, low)| (ms(at), low));
    assert_eq!(moved[1..5], sides);
    assert_eq!(moved.len(), 7);

    // The flag of an alarm at 23:59:52, two seconds from the start.
    let mut bus = powered("ds3231");
    bus.write(ms(10), 0x07, &[0x52, 0x59, 0x23, 0x80]).unwrap();
    bus.write(ms(11), 0x0e, &[0x05]).unwrap();
    bus.until(ms(2_500)).unwrap();
    let before = bus.at;
    bus.write(ms(2_500), 0x0f, &[0x00]).unwrap();
    bus.until(ms(4_000)).unwrap();
    let moved = &bus.moved;
    assert_eq!(moved.len(), 2, "{moved:?}");
    assert_eq!(moved[0], (ms(2_000), true));
    assert!(!moved[1].1 && moved[1].0 > before);
}

#[test]
fn a_ds3231_tells_how_warm_it_is_when_it_looks() {
    let warm = |bus: &mut Bus, celsius| {
        bus.hand(&[("time", start()), ("battery", 1.0), ("celsius", celsius)]);
    };
    let mut bus = powered("ds3231");
    assert_eq!(bus.read(ms(0), 0x11), [25, 0]);
    warm(&mut bus, -3.25);
    assert_eq!(bus.read(ms(1_000), 0x11), [25, 0]);
    assert_eq!(bus.read(ms(63_999), 0x11), [25, 0]);
    let cold = (-13_i16 << 6).to_be_bytes();
    assert_eq!(bus.read(ms(64_000), 0x11), cold);
    // Told to, it looks at once, and says it is done.
    warm(&mut bus, 31.5);
    bus.write(ms(64_500), 0x0e, &[0x20 | 0x1c]).unwrap();
    assert_eq!(bus.read(ms(64_500), 0x11), [31, 0x80]);
    assert_eq!(bus.read(ms(64_500), 0x0e), [0x1c]);
}

/// The datasheet does not say what it does then, so nothing is made up.
#[test]
fn a_time_that_is_none_stops_the_run() {
    for (register, byte) in [(0, 0x60), (1, 0x7a), (2, 0x24), (4, 0x00), (5, 0x13)] {
        let refused = powered("ds3231").write(ms(0), register, &[byte]);
        assert!(
            matches!(refused, Err(EngineError::Unsupported(_))),
            "{register}: {refused:?}"
        );
    }
}

/// As `RTClib` does with a `DS1307`: none of the seven, and the next is the first.
#[test]
fn a_day_of_the_week_left_at_zero_is_counted_on_from_there() {
    let mut bus = powered("ds1307");
    bus.write(ms(1), 0, &[0x59, 0x59, 0x23, 0x00]).unwrap();
    assert_eq!(bus.read::<4>(ms(500), 0), [0x59, 0x59, 0x23, 0x00]);
    assert_eq!(bus.read::<4>(ms(1_500), 0), [0x00, 0x00, 0x00, 0x01]);
}

/// The moments of a hand are those of the chip, to the ends of its calendar.
#[test]
fn a_moment_is_its_seconds_since_2000_and_back() {
    for (at, day, told) in [
        (0.0, 6, "2000-01-01 00:00:00"),
        (86_399.0, 6, "2000-01-01 23:59:59"),
        (5_184_000.0, 3, "2000-03-01 00:00:00"),
        (852_107_400.0, 5, "2027-01-01 08:30:00"),
        (3_155_759_999.0, 4, "2099-12-31 23:59:59"),
        // Past its ends it is the nearest there is.
        (-5.0, 6, "2000-01-01 00:00:00"),
        (1e12, 4, "2099-12-31 23:59:59"),
    ] {
        let mut bus = Bus::powered("ds3231", at, true);
        assert_eq!(bus.shown().unwrap(), told);
        assert_eq!(bus.read(ms(0), 3), [day], "{told}");
    }
}

#[test]
fn a_state_is_gone_back_to_exactly() {
    let mut bus = powered("ds3231");
    bus.write(ms(700), 0x07, &[0x05, 0x80, 0x80, 0x80]).unwrap();
    let mut kept = Vec::new();
    bus.clock.snapshot(&mut kept).unwrap();
    let at = bus.at;
    let once = bus.read::<19>(ms(20_000), 0);
    let mut other = Bus::new(Clock::new("ds3231", 0.0, false));
    other.clock.rewind(&mut &kept[..]).unwrap();
    other.at = at;
    assert_eq!(other.read::<19>(ms(20_000), 0), once);
    bus.clock.reset();
    assert_eq!(bus.shown().unwrap(), "2028-02-29 23:59:50");
}

#[test]
fn a_hand_sets_it_and_the_program_reads_that() {
    let set = |time: f64| [("time", time), ("battery", 1.0), ("celsius", 20.5)];
    let settings = set(start()).map(|(name, at)| (name, behaviour::Dial::new(at)));
    let mut bus = Bus::new(Coded::new("ds3231", &settings));
    bus.power(true);
    assert_eq!(bus.read(ms(100), 0x11), [20, 0x80]);
    let clock = bus.clock.works().clock().unwrap();
    assert_eq!(clock.asked().answered(), 1);
    // And to who asks any part what went on on its wire.
    assert_eq!(bus.clock.works().asked().unwrap().answered(), 1);
    // It shows the time by itself, with nobody asking.
    assert_eq!(bus.clock.next_event(), Some(ms(1_000)));
    bus.until(ms(1_000)).unwrap();
    assert_eq!(bus.shown().unwrap(), "2028-02-29 23:59:51");

    let other = date::read("2028-02-29T07:59:50").unwrap();
    bus.until(ms(1_299)).unwrap();
    bus.hand(&set(other));
    assert_eq!(bus.read(ms(1_300), 0), [0x50, 0x59, 0x07]);
    // The second begins as it is set.
    assert_eq!(bus.read(ms(2_299), 0), [0x50]);
    assert_eq!(bus.read(ms(2_300), 0), [0x51]);
    // To be told the same once more sets nothing.
    bus.hand(&set(other));
    assert_eq!(bus.read(ms(2_400), 0), [0x51]);
}

/// With the board off it goes on by its battery, and with none it forgets.
#[test]
fn without_its_battery_it_forgets_as_the_power_goes() {
    let set = |time: f64, battery: f64| [("time", time), ("battery", battery), ("celsius", 25.0)];
    for (out, forgot) in [(None, false), (Some(500), true), (Some(1_500), true)] {
        let mut bus = powered("ds3231");
        assert!(!bus.is_stopped(ms(10)));
        if out == Some(500) {
            bus.hand(&set(start(), 0.0));
            // For as long as the board feeds it, it goes on.
            assert_eq!(bus.read(ms(900), 0), [0x50]);
        }
        bus.until(ms(1_000)).unwrap();
        bus.power(false);
        if out == Some(1_500) {
            // Out for no more than a moment, and in again.
            bus.hand(&set(start(), 0.0));
            bus.hand(&set(start(), 1.0));
        }
        bus.until(ms(3_000)).unwrap();
        bus.power(true);
        let second = bus.read::<1>(ms(3_010), 0)[0];
        assert_eq!(second, if forgot { 0x00 } else { 0x53 });
        assert_eq!(bus.is_stopped(ms(3_020)), forgot, "{out:?}");
    }
    // One that never had any was never set.
    let mut bus = Bus::new(Clock::new("ds3231", start(), false));
    assert_eq!(bus.shown(), None);
    bus.power(true);
    assert!(bus.is_stopped(ms(10)));
    // Set by a hand, it no longer says that it stopped.
    bus.hand(&set(start() + 60.0, 0.0));
    assert!(!bus.is_stopped(ms(20)));
}

#[test]
fn a_clock_goes_back_to_a_state_with_what_a_hand_did() {
    let mut bus = powered("ds3231");
    bus.until(ms(1_000)).unwrap();
    let mut kept = Vec::new();
    bus.clock.snapshot(&mut kept).unwrap();
    bus.hand(&[("time", 0.0), ("battery", 1.0), ("celsius", 25.0)]);
    assert_eq!(bus.read(ms(1_200), 6), [0x00]);
    bus.clock.rewind(&mut &kept[..]).unwrap();
    bus.at = ms(1_000);
    assert_eq!(bus.read(ms(1_200), 6), [0x28]);
}
