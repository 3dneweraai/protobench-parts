//! The parts of this library that have code, each as an engine of the bench,
//! made of the module `pack.sh` built. What a test finds here is what a project
//! gets.

use std::{
    ops::Deref,
    path::Path,
    sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError},
};

use protobench_contracts::{
    Descriptor, Drive, Engine, EngineError, Input, Ohm, Output, PinId, Span, Stop, Time, Value,
};
use protobench_library::{Library, Package, pack_folder};
use protobench_parts::{Setting, Works};

static LIBRARY: LazyLock<Library> = LazyLock::new(|| {
    let folder = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
    let packed = pack_folder(folder);
    let packed = packed.unwrap_or_else(|wrong| panic!("{wrong}: run ./pack.sh first"));
    Library::read(&packed).unwrap_or_else(|wrong| panic!("{wrong}"))
});

/// What a part of this library says of itself.
///
/// # Panics
///
/// When there is none with this name.
#[must_use]
pub fn package(id: &str) -> &'static Package {
    let mut parts = LIBRARY.parts.iter();
    let part = parts.find(|package| package.id == id);
    part.unwrap_or_else(|| panic!("no part is called `{id}`"))
}

/// The ways of a part that only resist, with these settings: each from which
/// leg to which, and by how many ohms. Its contacts are not among them.
#[must_use]
pub fn resistances(id: &str, settings: &[Setting]) -> Vec<([usize; 2], f64)> {
    use protobench_library::{Element, How};
    let package = package(id);
    let all = package.branches.iter().zip(&package.ends);
    let all = all.filter_map(|(branch, (from, to))| match &branch.is {
        Element::Ohms(ohms) if branch.how != How::Contact => {
            Some(([*from, *to], ohms.with(settings)))
        }
        _ => None,
    });
    all.collect()
}

/// A setting of a part, which a test moves while it runs.
#[derive(Debug, Clone)]
pub struct Dial(Arc<Mutex<f64>>);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Dial {
    /// One that is at `at`.
    #[must_use]
    pub fn new(at: f64) -> Self {
        Self(Arc::new(Mutex::new(at)))
    }

    /// Moves it.
    pub fn set(&self, at: f64) {
        *lock(&self.0) = at;
    }

    /// What it is at.
    #[must_use]
    pub fn get(&self) -> f64 {
        *lock(&self.0)
    }
}

/// What a part shows, for a test that has to hold it before the part is made.
#[derive(Debug)]
pub struct Seen<T: 'static>(Arc<Mutex<&'static T>>);

impl<T> Clone for Seen<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T: Default> Seen<T> {
    /// One that shows nothing yet.
    #[allow(clippy::new_without_default)]
    #[must_use]
    pub fn new() -> Self {
        Self::of(T::default())
    }
}

impl<T> Seen<T> {
    /// One that shows this until its part is made.
    #[must_use]
    pub fn of(shown: T) -> Self {
        Self(Arc::new(Mutex::new(Box::leak(Box::new(shown)))))
    }
}

impl<T: Clone> Seen<T> {
    fn follow(&self, shown: Option<&T>) {
        if let Some(shown) = shown {
            *lock(&self.0) = Box::leak(Box::new(shown.clone()));
        }
    }
}

impl<T> Deref for Seen<T> {
    type Target = T;

    fn deref(&self) -> &T {
        *lock(&self.0)
    }
}

/// A part on the bench: its code, and what listens at its legs for it.
pub struct Coded {
    works: Box<dyn Works>,
    engine: Box<dyn Engine>,
    dials: Vec<(&'static str, Dial)>,
    were: Vec<f64>,
    /// What each leg does, as the bench was told.
    drives: Vec<Drive>,
    /// What its first branch was last said to be, in ohms.
    resists: Option<f64>,
    /// The key that is down as it begins, each time it does.
    begins: Option<usize>,
}

impl Coded {
    /// The part `id` with these settings.
    ///
    /// # Panics
    ///
    /// When it is not one that has code and legs to drive.
    #[must_use]
    pub fn new(id: &str, dials: &[(&'static str, Dial)]) -> Self {
        let settings: Vec<Setting> = dials.iter().map(|(name, at)| (*name, at.get())).collect();
        let works = protobench_parts::works(package(id), &settings);
        let works = works.unwrap_or_else(|wrong| panic!("{wrong}"));
        let works = works.unwrap_or_else(|| panic!("`{id}` has no code"));
        let engine = works.engine();
        let engine = engine.unwrap_or_else(|| panic!("`{id}` drives no legs"));
        Self {
            drives: vec![Drive::HighZ; engine.descriptor().pins.len()],
            resists: None,
            begins: None,
            engine,
            works,
            dials: dials.to_vec(),
            were: settings.iter().map(|(_, at)| *at).collect(),
        }
    }

    /// What it shows and how it moves.
    #[must_use]
    pub fn works(&self) -> &dyn Works {
        &*self.works
    }

    /// What it shows and how it moves, for a hand to set it.
    pub fn works_mut(&mut self) -> &mut dyn Works {
        &mut *self.works
    }

    /// What it does with one of its legs.
    #[must_use]
    pub fn drives(&self, leg: PinId) -> Drive {
        self.drives[usize::from(leg.0)]
    }

    /// What its first branch is, in ohms, with so many volts across it. None
    /// until it says so.
    ///
    /// # Panics
    ///
    /// When it stops the run.
    pub fn resists(&mut self, volts: f64) -> Option<f64> {
        let mut now = Vec::new();
        let went = self.works.pass(Span::from_ms(1), volts, &mut now);
        went.unwrap();
        for (_, ohms) in now.into_iter().filter(|(branch, _)| *branch == 0) {
            self.resists = Some(ohms);
        }
        self.resists
    }

    /// Where what moves in it ends when it has a second to get there, in
    /// degrees.
    ///
    /// # Panics
    ///
    /// When it stops the run.
    pub fn told(&mut self) -> f64 {
        let went = self.works.pass(Span::from_ms(1000), 5.0, &mut Vec::new());
        went.unwrap();
        self.works.moves().angle
    }

    /// Holds down the key with this printed on it, or lets go of it.
    ///
    /// # Panics
    ///
    /// When it has none, or stops the run.
    pub fn press(&mut self, id: &str, key: &str, is_down: bool) {
        let key = package(id).keys.named(key);
        let key = key.unwrap_or_else(|| panic!("`{id}` has no such key"));
        let now = self.engine.now();
        self.works.press(now, key, is_down).unwrap();
    }

    /// The same part with this key down from the start, and again from the start
    /// when it is reset.
    #[must_use]
    pub fn holding(mut self, id: &str, key: &str) -> Self {
        self.press(id, key, true);
        self.begins = package(id).keys.named(key);
        self
    }

    /// Tells it of a dial that moved.
    #[allow(clippy::float_cmp)]
    fn hand(&mut self) -> Result<(), EngineError> {
        let now: Vec<f64> = self.dials.iter().map(|(_, dial)| dial.get()).collect();
        if now != self.were {
            let names = self.dials.iter().map(|(name, _)| *name);
            let settings: Vec<Setting> = names.zip(now.iter().copied()).collect();
            self.works.set(&settings)?;
            self.were = now;
        }
        Ok(())
    }
}

impl Engine for Coded {
    fn descriptor(&self) -> &Descriptor {
        self.engine.descriptor()
    }

    fn now(&self) -> Time {
        self.engine.now()
    }

    fn next_event(&self) -> Option<Time> {
        self.engine.next_event()
    }

    fn advance(&mut self, deadline: Time, out: &mut Vec<Output>) -> Result<Stop, EngineError> {
        self.hand()?;
        let first = out.len();
        let stop = self.engine.advance(deadline, out)?;
        for output in &out[first..] {
            if let Output::Drive { pin, drive } = output {
                self.drives[usize::from(pin.0)] = *drive;
            }
        }
        Ok(stop)
    }

    fn apply(&mut self, at: Time, input: Input) -> Result<(), EngineError> {
        self.hand()?;
        self.engine.apply(at, input)
    }

    fn reset(&mut self) {
        self.drives.fill(Drive::HighZ);
        self.engine.reset();
        if let Some(key) = self.begins {
            // What it says of it is heard by the next that is asked of it.
            let _ = self.works.press(Time::ZERO, key, true);
        }
    }

    fn snapshot(&self, to: &mut Vec<u8>) -> Result<(), EngineError> {
        self.drives.to_state(to);
        self.works.save(to);
        self.engine.snapshot(to)
    }

    fn rewind(&mut self, from: &mut &[u8]) -> Result<(), EngineError> {
        self.drives = Value::from_state(from)?;
        self.works.restore(from)?;
        self.engine.rewind(from)
    }
}

/// The glass of a display of characters.
pub type Screen = Seen<protobench_parts::Screen>;
/// The glass of a display of dots.
pub type Panel = Seen<protobench_parts::Panel>;
/// The lights of a strip.
pub type Pixels = Seen<protobench_parts::Pixels>;

/// The eight lights of a strip, all dark.
#[must_use]
pub fn eight_lights() -> Pixels {
    Seen::of(protobench_parts::Pixels::new(8))
}

/// What a buzzer is given.
pub type Tone = Seen<protobench_parts::Tone>;

macro_rules! legs {
    ($(#[$what:meta])* $part:ident { $($leg:ident = $at:literal),* }) => {
        $(#[$what])*
        #[derive(Debug, Clone, Copy)]
        pub struct $part;

        #[allow(missing_docs)]
        impl $part {
            $(pub const $leg: PinId = PinId($at);)*
        }
    };
}

legs!(
    /// An HC-SR04.
    Ranger { VCC = 0, TRIG = 1, ECHO = 2, GND = 3 }
);
legs!(
    /// An HC-SR501.
    Motion { VCC = 0, OUT = 1, GND = 2 }
);
legs!(
    /// An SG90.
    Servo { GND = 0, VCC = 1, SIGNAL = 2 }
);
legs!(
    /// A DHT11 or a DHT22.
    Dht { VCC = 0, DATA = 1, NC = 2, GND = 3 }
);
legs!(
    /// A DS18B20.
    Thermometer { GND = 0, DQ = 1, VDD = 2 }
);
legs!(
    /// A 74HC595.
    ShiftRegister {
        GND = 7, Q7S = 8, MR = 9, SHCP = 10, STCP = 11, OE = 12, DS = 13, VCC = 15
    }
);
legs!(
    /// A strip of eight WS2812.
    Strip { VCC = 0, DIN = 1, GND = 2 }
);
legs!(
    /// A buzzer with no oscillator of its own.
    Buzzer { PLUS = 0, MINUS = 1 }
);
legs!(
    /// An NE555, and the points inside it that its memory hears and drives.
    Timer { GND = 0, RESET = 3, VCC = 7, OVER = 9, UNDER = 10, ON = 11 }
);
legs!(
    /// A speaker.
    Speaker { PLUS = 0, MINUS = 1 }
);
legs!(
    /// An electret microphone with a MAX4466.
    Microphone { OUT = 0, GND = 1, VCC = 2 }
);
legs!(
    /// A display of two lines of 16 characters.
    Lcd { GND = 0, VCC = 1, SDA = 2, SCL = 3 }
);
legs!(
    /// The same display with its own sixteen pins.
    BareLcd {
        VSS = 0, VDD = 1, V0 = 2, RS = 3, RW = 4, E = 5, D0 = 6, A = 14, K = 15
    }
);
legs!(
    /// A display of 128 by 64 dots.
    Oled { GND = 0, VCC = 1, SCL = 2, SDA = 3 }
);
legs!(
    /// A display in colours with an ST7735S.
    Tft { VCC = 0, GND = 1, CS = 2, RESET = 3, A0 = 4, SDA = 5, SCK = 6, LED = 7 }
);
legs!(
    /// A 28BYJ-48 on its ULN2003, with its four inputs.
    GearedStepper { GND = 4, VCC = 5 }
);
legs!(
    /// A NEMA 17, by the two ends of each coil.
    BipolarStepper { A_PLUS = 0, A_MINUS = 1, B_PLUS = 2, B_MINUS = 3 }
);
legs!(
    /// An A4988 on its board.
    StepDriver {
        ENABLE = 0, MS1 = 1, MS2 = 2, MS3 = 3, RESET = 4, SLEEP = 5, STEP = 6, DIR = 7,
        GND = 8, VDD = 9, OUT_1B = 10, OUT_1A = 11, OUT_2A = 12, OUT_2B = 13, VMOT = 15
    }
);
legs!(
    /// A supply that goes in the wall.
    Adapter { PLUS = 0, MINUS = 1 }
);
legs!(
    /// A DS1307 or a DS3231.
    Clock { GND = 0, VCC = 1, SDA = 2, SCL = 3, SQW = 4 }
);

// Each makes the part it is named by, and not itself.
#[allow(clippy::new_ret_no_self)]
mod made {
    use super::{
        Adapter, BareLcd, BipolarStepper, Buzzer, Clock, Coded, Dht, Dial, GearedStepper, Lcd,
        Microphone, Motion, Ohm, Oled, Panel, PinId, Pixels, Ranger, Screen, Servo, ShiftRegister,
        Span, Speaker, StepDriver, Strip, Thermometer, Timer, Tone,
    };

    impl GearedStepper {
        /// The input of each coil, in the order they are printed.
        pub const IN: [PinId; 4] = [PinId(0), PinId(1), PinId(2), PinId(3)];
        /// Steps in a turn of its shaft: 32 to one of the motor, and 63.68 of
        /// those to one of the shaft.
        pub const STEPS: f64 = 32.0 * 25_792.0 / 405.0;

        /// One at rest.
        #[must_use]
        pub fn new() -> Coded {
            Coded::new("stepper", &[])
        }
    }

    impl BipolarStepper {
        /// The two ends of the first coil.
        pub const A: [PinId; 2] = [Self::A_PLUS, Self::A_MINUS];
        /// The same of the second.
        pub const B: [PinId; 2] = [Self::B_PLUS, Self::B_MINUS];
        /// What each coil is, in ohms.
        pub const COIL: f64 = 1.5;
        /// Steps in a turn.
        pub const STEPS: f64 = 200.0;

        /// One at rest.
        #[must_use]
        pub fn new() -> Coded {
            Coded::new("nema17", &[])
        }
    }

    impl StepDriver {
        /// How small its steps are.
        pub const MS: [PinId; 3] = [Self::MS1, Self::MS2, Self::MS3];
        /// Where the first coil goes, from which to which its current is
        /// counted.
        pub const COIL_1: [PinId; 2] = [Self::OUT_1A, Self::OUT_1B];
        /// The same of the second.
        pub const COIL_2: [PinId; 2] = [Self::OUT_2A, Self::OUT_2B];

        /// One with its screw at so many amperes.
        #[must_use]
        pub fn new(limit: Dial) -> Coded {
            Coded::new("a4988", &[("limit", limit)])
        }
    }

    impl Adapter {
        /// One of so many volts.
        #[must_use]
        pub fn new(volts: f64) -> Coded {
            Coded::new("supply", &[("volts", Dial::new(volts))])
        }
    }

    impl Clock {
        /// The address of both on the bus.
        pub const ADDRESS: u8 = 0x68;

        /// The `ds1307` or the `ds3231`, set to so many seconds since 2000,
        /// with its battery in or out.
        #[must_use]
        pub fn new(id: &str, time: f64, battery: bool) -> Coded {
            let battery = Dial::new(f64::from(u8::from(battery)));
            let mut dials = vec![("time", Dial::new(time)), ("battery", battery)];
            if id == "ds3231" {
                dials.push(("celsius", Dial::new(25.0)));
            }
            Coded::new(id, &dials)
        }
    }

    impl Ranger {
        /// One with something so many centimeters away.
        #[must_use]
        pub fn new(distance: Dial) -> Coded {
            Coded::new("distance_sensor", &[("cm", distance)])
        }
    }

    impl Motion {
        /// One, and whether something moves in front of it.
        #[must_use]
        pub fn new(moving: Dial) -> Coded {
            Coded::new("motion_sensor", &[("moving", moving)])
        }
    }

    impl Servo {
        /// One out of its box.
        #[must_use]
        pub fn new() -> Coded {
            Coded::new("servo", &[])
        }
    }

    impl Dht {
        /// The `dht11` or the `dht22`, in air so warm and so damp.
        #[must_use]
        pub fn new(id: &str, celsius: Dial, percent: Dial) -> Coded {
            Coded::new(id, &[("celsius", celsius), ("humidity", percent)])
        }
    }

    impl Thermometer {
        /// The `which`th of them, from 0, where it is so warm.
        #[must_use]
        pub fn new(celsius: Dial, which: u8) -> Coded {
            let number = Dial::new(f64::from(which));
            Coded::new("ds18b20", &[("celsius", celsius), ("number", number)])
        }
    }

    impl ShiftRegister {
        /// The outputs, `Q0` to `Q7`: pin 15, then pins 1 to 7.
        pub const Q: [PinId; 8] = [
            PinId(14),
            PinId(0),
            PinId(1),
            PinId(2),
            PinId(3),
            PinId(4),
            PinId(5),
            PinId(6),
        ];

        /// What an output is to its supply, or to ground.
        pub const OUTPUT: Ohm = Ohm(30.0);

        /// One with nothing in it.
        #[must_use]
        pub fn new() -> Coded {
            Coded::new("shift_register", &[])
        }
    }

    impl Strip {
        /// One that shows on `pixels`.
        #[must_use]
        pub fn new(pixels: &Pixels) -> Coded {
            let coded = Coded::new("ws2812", &[]);
            pixels.follow(coded.works().pixels());
            coded
        }
    }

    impl Buzzer {
        /// One that sounds in `tone`.
        #[must_use]
        pub fn new(tone: &Tone) -> Coded {
            let coded = Coded::new("passive_buzzer", &[]);
            tone.follow(coded.works().tone());
            coded
        }
    }

    impl Timer {
        /// One with no power yet.
        #[must_use]
        pub fn new() -> Coded {
            Coded::new("ne555", &[])
        }
    }

    impl Speaker {
        /// One that sounds in `tone`.
        #[must_use]
        pub fn new(tone: &Tone) -> Coded {
            let coded = Coded::new("speaker", &[]);
            tone.follow(coded.works().tone());
            coded
        }
    }

    impl Microphone {
        /// One that hears a hum so loud, from 0 to 1.
        #[must_use]
        pub fn new(loud: Dial) -> Coded {
            Coded::new("max4466", &[("loud", loud)])
        }
    }

    impl Lcd {
        /// Its address on the bus.
        pub const ADDRESS: u8 = 0x27;
        /// How long a blinking cursor is dark, and then not: the 409.6 ms
        /// of the HD44780, at the usual 270 kHz.
        pub const BLINK: Span = Span::from_us(409_600);

        /// One that shows on `screen`.
        #[must_use]
        pub fn new(screen: &Screen) -> Coded {
            let coded = Coded::new("lcd", &[]);
            screen.follow(coded.works().screen());
            coded
        }
    }

    impl BareLcd {
        /// One that shows on `screen`.
        #[must_use]
        pub fn new(screen: &Screen) -> Coded {
            let coded = Coded::new("lcd_parallel", &[]);
            screen.follow(coded.works().screen());
            coded
        }
    }

    impl Oled {
        /// Its address on the bus.
        pub const ADDRESS: u8 = 0x3c;

        /// One that shows on `panel`.
        #[must_use]
        pub fn new(panel: &Panel) -> Coded {
            let coded = Coded::new("oled", &[]);
            panel.follow(coded.works().panel());
            coded
        }
    }
}
