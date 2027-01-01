//! A clock with a calendar and a battery of its own, on an I²C bus: a DS3231,
//! which knows how warm it is and has two alarms, or a DS1307, the older one.
//!
//! Both keep the time in seven registers, two decimal digits in each, and go
//! on with their battery when the board is off. What a master reads is the
//! time as it was when it called, so that a second that passes half way does
//! not mix two times.
//!
//! It keeps the time of the simulation, to the second: how much a real one
//! gains or loses, two minutes a year for the DS3231 and some minutes a month
//! for the DS1307, is not simulated.

mod moment;

use moment::FORGOT;
pub use moment::Moment;
use protobench_part::{Bench, Hours, Leg, Span, Time};

const GND: Leg = Leg(0);
/// What tells of an alarm, or makes a square wave.
const SQW: Leg = Leg(4);
/// What it is to ground while it pulls it low, in ohms.
const LOW: f64 = 50.0;

/// Its settings, by their places: the moment it is set to, whether its battery
/// is in and how warm it is around it. Only the DS3231 has the last.
const TIME: usize = 0;
const BATTERY: usize = 1;
const CELSIUS: usize = 2;

/// Which of the two it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockChip {
    /// The good one, with its crystal inside.
    Ds3231,
    /// The older one, of 5 V only, with 56 bytes of memory.
    Ds1307,
}

/// What a hand did to it that it did not mind yet.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hand {
    /// What it was last set to, in seconds since 2000, and whether that is
    /// new.
    date: f64,
    is_set: bool,
    /// Whether its battery is in, and whether it was taken out, for a moment
    /// even.
    battery: bool,
    is_out: bool,
    celsius: f64,
}

impl Hand {
    /// A clock as its settings have it from the start.
    fn new(bench: &Bench) -> Self {
        Self {
            date: bench.setting(TIME),
            is_set: false,
            battery: bench.setting(BATTERY) != 0.0,
            is_out: false,
            celsius: bench.setting(CELSIUS),
        }
    }

    /// What its settings have now. The same date once more sets nothing.
    fn does(&mut self, bench: &Bench) {
        let now = Self::new(bench);
        self.is_out |= self.battery && !now.battery;
        self.is_set |= now.date.to_bits() != self.date.to_bits();
        (self.date, self.battery, self.celsius) = (now.date, now.battery, now.celsius);
    }
}

/// Two decimal digits in a byte.
fn digits(number: u8) -> u8 {
    ((number / 10) << 4) | (number % 10)
}

/// The number two decimal digits say, if it is one of these.
fn number(byte: u8, from: u8, to: u8) -> Result<u8, String> {
    let number = (byte >> 4) * 10 + (byte & 0x0f);
    if byte & 0x0f < 10 && (from..=to).contains(&number) {
        Ok(number)
    } else {
        // The datasheet does not say what it does then.
        Err(format!(
            "a clock told {byte:#04x} where two decimal digits from {from} to {to} go"
        ))
    }
}

/// The chip, for a part that has one to call for all it hears.
#[derive(Debug)]
#[allow(clippy::struct_excessive_bools)]
pub struct Clock {
    chip: ClockChip,
    /// What it shows, the day of the week as it counts it, and whether it
    /// tells the hours up to 12.
    shows: Moment,
    weekday: u8,
    is_twelve: bool,
    /// When the second it shows began. A chip that stands still has none.
    since: Option<Time>,
    /// Until when it was followed.
    at: Time,
    /// The registers after the time: the alarms, the control, the status and
    /// what it is out by, or the memory.
    kept: [u8; 57],
    /// Where the next byte is read or written, and whether the master has yet
    /// to say it.
    pointer: u8,
    is_told: bool,
    /// The time as it was when the master called.
    latched: [u8; 7],
    battery: bool,
    celsius: f64,
    /// How warm it was when it last looked, in quarters of a degree, and in
    /// how many seconds it looks again.
    felt: i32,
    looks: u8,
    hand: Hand,
    /// Whether the board feeds it.
    fed: bool,
    /// The time a person sees on it, and how often it was read.
    shown: Hours,
}

const SECOND: Span = Span::from_ms(1_000);

/// How many halves of a wave of so many a second passed.
fn halves(passed: Span, rate: u32) -> u128 {
    u128::from(passed.as_ps()) * u128::from(rate) * 2 / u128::from(SECOND.as_ps())
}

impl Clock {
    /// The registers after the time, by their number in the DS3231.
    const CONTROL: u8 = 0x0e;
    const STATUS: u8 = 0x0f;
    /// The one of the DS1307, before its memory.
    const OLD_CONTROL: u8 = 0x07;
    /// It stopped since somebody last said it had not.
    const STOPPED: u8 = 0x80;
    /// How often a DS3231 looks at how warm it is.
    const LOOKS: u8 = 64;

    /// A chip as a hand left it: with no battery nothing was kept of what it
    /// was set to.
    pub fn new(chip: ClockChip, bench: &mut Bench) -> Self {
        let hand = Hand::new(bench);
        let mut clock = Self {
            chip,
            shows: FORGOT,
            weekday: 1,
            is_twelve: false,
            since: None,
            at: Time::ZERO,
            kept: [0; 57],
            pointer: 0,
            is_told: false,
            latched: [0; 7],
            battery: hand.battery,
            celsius: 25.0,
            felt: 100,
            looks: Self::LOOKS,
            hand,
            fed: false,
            shown: Hours::default(),
        };
        clock.forget();
        if hand.battery {
            clock.set(Time::ZERO, Moment::after(hand.date));
        }
        clock.mind(bench, Time::ZERO);
        clock.look();
        clock.asks(bench);
        clock
    }

    /// A hand did something to it. It is minded by the next second, or sooner
    /// if somebody asks.
    pub fn hand(&mut self, bench: &Bench) {
        self.hand.does(bench);
    }

    /// Does what a hand did to it since it last looked, and shows it the time.
    fn mind(&mut self, bench: &mut Bench, at: Time) {
        let hand = self.hand;
        (self.hand.is_set, self.hand.is_out) = (false, false);
        self.celsius = hand.celsius.clamp(-40.0, 85.0);
        self.battery = hand.battery;
        // Out for a moment with the board off, it forgets for good.
        if hand.is_out && !self.fed {
            self.forget();
        }
        if hand.is_set && (self.fed || self.battery) {
            self.set(at, Moment::after(hand.date));
        }
        let shown = self.since.map(|_| self.shows.seconds());
        if shown != self.shown.at {
            self.shown.at = shown;
            bench.show(&self.shown);
        }
    }

    /// Somebody sets it, at `at`, to a moment there is.
    fn set(&mut self, at: Time, to: Moment) {
        (self.at, self.since) = (at, Some(at));
        (self.shows, self.weekday) = (to, to.weekday());
        if self.chip == ClockChip::Ds3231 {
            *self.register(Self::STATUS) &= !Self::STOPPED;
        }
    }

    /// Whether it pulls its SQW pin low at `at`: a square wave, or an alarm
    /// that went off. Nothing else moves that pin, and it needs a pull-up.
    fn pulls(&self, at: Time) -> bool {
        let control = self.control();
        if self.is_interrupt() {
            let status = self.kept[usize::from(Self::STATUS - 7)];
            return control & status & 0b11 != 0;
        }
        match (self.rate(), self.since) {
            // Low in the first half of each.
            (Some(rate), Some(since)) => halves(at - since, rate).is_multiple_of(2),
            // Held where the program put it.
            _ => self.chip == ClockChip::Ds1307 && control & 0x80 == 0,
        }
    }

    fn control(&self) -> u8 {
        self.kept[usize::from(match self.chip {
            ClockChip::Ds3231 => Self::CONTROL - 7,
            ClockChip::Ds1307 => Self::OLD_CONTROL - 7,
        })]
    }

    /// Whether SQW is what tells of an alarm.
    fn is_interrupt(&self) -> bool {
        self.chip == ClockChip::Ds3231 && self.control() & 0b100 != 0
    }

    /// How many times a second SQW goes up and down, if it does.
    fn rate(&self) -> Option<u32> {
        let control = self.control();
        match self.chip {
            ClockChip::Ds3231 if self.is_interrupt() => None,
            ClockChip::Ds3231 => Some([1, 1_024, 4_096, 8_192][usize::from(control >> 3 & 0b11)]),
            ClockChip::Ds1307 if control & 0x10 == 0 => None,
            ClockChip::Ds1307 => Some([1, 4_096, 8_192, 32_768][usize::from(control & 0b11)]),
        }
    }

    /// One of the registers after the time.
    fn register(&mut self, number: u8) -> &mut u8 {
        &mut self.kept[usize::from(number - 7)]
    }

    /// The last register there is.
    fn last(&self) -> u8 {
        match self.chip {
            ClockChip::Ds3231 => 0x12,
            ClockChip::Ds1307 => 0x3f,
        }
    }

    /// As it is after it had no power at all.
    fn forget(&mut self) {
        (self.shows, self.weekday, self.is_twelve) = (FORGOT, 1, false);
        (self.since, self.kept) = (None, [0; 57]);
        match self.chip {
            ClockChip::Ds3231 => {
                *self.register(Self::CONTROL) = 0x1c;
                *self.register(Self::STATUS) = 0x88;
            }
            ClockChip::Ds1307 => *self.register(Self::OLD_CONTROL) = 0x03,
        }
    }

    /// Goes on to `at`, second by second.
    fn pass(&mut self, bench: &mut Bench, at: Time) {
        self.at = at;
        while let Some(since) = self.since.filter(|since| at - *since >= SECOND) {
            self.since = Some(since + SECOND);
            if self.shows.tick() {
                self.weekday = self.weekday % 7 + 1;
            }
            if self.chip == ClockChip::Ds3231 {
                self.rings();
                self.looks -= 1;
                if self.looks == 0 {
                    self.look();
                }
            }
        }
        self.mind(bench, at);
    }

    fn look(&mut self) {
        self.looks = Self::LOOKS;
        // From -160 to 340.
        #[allow(clippy::cast_possible_truncation)]
        let quarters = libm::round(self.celsius * 4.0) as i32;
        self.felt = quarters;
    }

    /// Raises the flag of an alarm whose time this second is.
    fn rings(&mut self) {
        let time = self.time();
        // Seconds, minutes, hours, and the day of the month or of the week.
        // The bit on top of each says not to mind it.
        let is_now = |alarm: &[u8], from: usize| {
            let same = |(n, set): (usize, &u8)| {
                let (is_any, set) = (set & 0x80 != 0, set & 0x7f);
                let shown = match n {
                    3 if set & 0x40 != 0 => self.weekday | 0x40,
                    3 => time[4],
                    n => time[n],
                };
                is_any || set == shown
            };
            (from..4).zip(alarm).all(same)
        };
        let first = is_now(&self.kept[..4], 0);
        let second = self.shows.second == 0 && is_now(&self.kept[4..7], 1);
        *self.register(Self::STATUS) |= u8::from(first) | u8::from(second) << 1;
    }

    /// The seven registers of the time.
    fn time(&self) -> [u8; 7] {
        let hour = match (self.is_twelve, self.shows.hour) {
            (false, hour) => digits(hour),
            (true, hour) => {
                let after_noon = u8::from(hour >= 12) << 5;
                0x40 | after_noon | digits((hour + 11) % 12 + 1)
            }
        };
        let stands_still = self.chip == ClockChip::Ds1307 && self.since.is_none();
        [
            digits(self.shows.second) | u8::from(stands_still) << 7,
            digits(self.shows.minute),
            hour,
            self.weekday,
            digits(self.shows.day),
            digits(self.shows.month),
            // At most 99.
            digits(u8::try_from(self.shows.year - 2000).unwrap_or(0)),
        ]
    }

    /// Writes one of the seven registers of the time.
    fn set_time(&mut self, at: Time, register: u8, byte: u8) -> Result<(), String> {
        match register {
            0 => {
                self.shows.second = number(byte & 0x7f, 0, 59)?;
                // The second begins as it is written. A DS1307 stands still
                // for as long as the bit on top is set.
                let stands_still = self.chip == ClockChip::Ds1307 && byte & 0x80 != 0;
                self.since = (!stands_still).then_some(at);
            }
            1 => self.shows.minute = number(byte & 0x7f, 0, 59)?,
            2 => {
                self.is_twelve = byte & 0x40 != 0;
                self.shows.hour = if self.is_twelve {
                    number(byte & 0x1f, 1, 12)? % 12 + 12 * (byte >> 5 & 1)
                } else {
                    number(byte & 0x3f, 0, 23)?
                };
            }
            // Its days have no names, only an order. RTClib leaves a DS1307 at
            // zero, which is none of them, and it counts on from there.
            3 => self.weekday = byte & 0x07,
            4 => self.shows.day = number(byte & 0x3f, 1, 31)?,
            // The bit on top, in the DS3231, is the century.
            5 => self.shows.month = number(byte & 0x1f, 1, 12)?,
            _ => self.shows.year = 2000 + u16::from(number(byte, 0, 99)?),
        }
        Ok(())
    }

    fn write(&mut self, at: Time, byte: u8) -> Result<(), String> {
        match (self.chip, self.pointer) {
            (_, register @ 0..=6) => self.set_time(at, register, byte)?,
            (ClockChip::Ds3231, Self::CONTROL) => {
                if byte & 0x80 != 0 {
                    return Err("a clock told to stand still on its battery".into());
                }
                // Told to look at how warm it is, it does, and says it is done.
                if byte & 0x20 != 0 {
                    self.look();
                }
                *self.register(Self::CONTROL) = byte & !0x20;
            }
            (ClockChip::Ds3231, Self::STATUS) => {
                // Its flags are put out by a program and never lit.
                let flags = *self.register(Self::STATUS) & byte & 0x83;
                *self.register(Self::STATUS) = flags | byte & 0x08;
            }
            // How warm it is, nobody says to it.
            (ClockChip::Ds3231, 0x11 | 0x12) => {}
            (_, register) => *self.register(register) = byte,
        }
        self.next_register();
        Ok(())
    }

    fn next_register(&mut self) {
        self.pointer = if self.pointer >= self.last() {
            0
        } else {
            self.pointer + 1
        };
    }

    /// Somebody calls its address on the bus, to read or to write.
    pub fn called(&mut self, bench: &mut Bench, at: Time, reads: bool) {
        self.pass(bench, at);
        self.latched = self.time();
        self.is_told = reads;
        if reads {
            self.shown.asked.answered += 1;
            bench.show(&self.shown);
        }
        self.goes_on(bench, at);
    }

    /// A byte for it: where to read or write, and then what to write.
    pub fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) {
        self.pass(bench, at);
        if self.is_told {
            if let Err(why) = self.write(at, byte) {
                bench.refuse(&why);
            }
        } else {
            (self.pointer, self.is_told) = (byte % (self.last() + 1), true);
        }
        self.goes_on(bench, at);
    }

    /// The next byte for who reads.
    pub fn give(&mut self, bench: &mut Bench, at: Time) -> u8 {
        self.pass(bench, at);
        let [.., whole, quarters] = (self.felt << 6).to_be_bytes();
        let byte = match (self.chip, self.pointer) {
            (_, register @ 0..=6) => self.latched[usize::from(register)],
            (ClockChip::Ds3231, 0x11) => whole,
            (ClockChip::Ds3231, 0x12) => quarters,
            (_, register) => *self.register(register),
        };
        self.next_register();
        // Around again, it is a new time.
        if self.pointer == 0 {
            self.latched = self.time();
        }
        self.goes_on(bench, at);
        byte
    }

    /// When it next does something by itself. While an alarm may move its pin,
    /// each second as it begins; while it makes a square wave, each side of it.
    /// All the rest it works out when it is asked, and once a second for a
    /// hand: what one does is minded by the next second, or sooner if somebody
    /// asks.
    fn next(&self) -> Time {
        let Some(since) = self.since else {
            return self.at + SECOND;
        };
        if let Some(rate) = self.rate() {
            let second = u128::from(SECOND.as_ps());
            let half = halves(self.at - since, rate) + 1;
            let after = (half * second).div_ceil(u128::from(rate) * 2);
            if let Ok(ps) = u64::try_from(after) {
                return since + Span::from_ps(ps);
            }
        }
        since + SECOND
    }

    fn asks(&self, bench: &mut Bench) {
        bench.wake_at(self.next());
    }

    /// Does with its pin what it is to do from here on, and asks to be called
    /// for the next time it changes.
    fn goes_on(&self, bench: &mut Bench, at: Time) {
        if self.pulls(at) {
            bench.pull(SQW, GND, LOW);
        } else {
            bench.let_go(SQW);
        }
        self.asks(bench);
    }

    /// The time it asked for came.
    pub fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.pass(bench, at);
        self.goes_on(bench, at);
    }

    /// The board feeds it, or no longer does, and then its battery has to.
    pub fn fed(&mut self, bench: &mut Bench, at: Time, is_fed: bool) {
        self.pass(bench, at);
        self.fed = is_fed;
        if is_fed {
            // It starts to count by itself, and says that it had stopped.
            if self.since.is_none() && self.chip == ClockChip::Ds3231 {
                self.since = Some(at);
            }
            if self.chip == ClockChip::Ds3231 {
                self.look();
            }
        } else {
            (self.pointer, self.is_told) = (0, false);
            if !self.battery {
                self.forget();
            }
        }
        self.mind(bench, at);
        self.goes_on(bench, at);
    }
}
