//! The parts of this library that have code, each as an engine of the bench,
//! made of the module `pack.sh` built. What a test finds here is what a project
//! gets.

use std::{
    ops::Deref,
    path::Path,
    sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError},
};

use protobench_contracts::{
    Descriptor, Engine, EngineError, Input, Ohm, Output, PinId, Span, Stop, Time,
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
        Self(Arc::new(Mutex::new(Box::leak(Box::default()))))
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
        Self {
            engine: engine.unwrap_or_else(|| panic!("`{id}` drives no legs")),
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
        self.engine.advance(deadline, out)
    }

    fn apply(&mut self, at: Time, input: Input) -> Result<(), EngineError> {
        self.hand()?;
        self.engine.apply(at, input)
    }

    fn reset(&mut self) {
        self.engine.reset();
    }

    fn snapshot(&self, to: &mut Vec<u8>) -> Result<(), EngineError> {
        self.works.save(to);
        self.engine.snapshot(to)
    }

    fn rewind(&mut self, from: &mut &[u8]) -> Result<(), EngineError> {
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
    /// A display of two lines of 16 characters.
    Lcd { GND = 0, VCC = 1, SDA = 2, SCL = 3 }
);
legs!(
    /// A display of 128 by 64 dots.
    Oled { GND = 0, VCC = 1, SCL = 2, SDA = 3 }
);

// Each makes the part it is named by, and not itself.
#[allow(clippy::new_ret_no_self)]
mod made {
    use super::{
        Buzzer, Coded, Dht, Dial, Lcd, Motion, Ohm, Oled, Panel, PinId, Pixels, Ranger, Screen,
        Servo, ShiftRegister, Span, Strip, Tone,
    };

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
