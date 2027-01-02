//! The motion sensor of every kit, an MPU6050 on its board, the GY-521: how
//! it is tilted, how fast it turns, how it is pushed and how warm it is.
//!
//! It is in a hand. The hand takes it to where it is told at a speed a hand
//! goes at, and the sensor feels what comes of that: the weight of things in
//! its three axes, and the turning while it turns. So the angle a sketch works
//! out from one agrees with the angle it adds up from the other.
//!
//! It is a perfect one. A real one is some degrees a second and some
//! hundredths of a g out while it is still, no two by the same, and trembles
//! a little, which is why a sketch measures that first. Its filter does not
//! delay what it feels either, and its gyroscope takes no time to start, which
//! a real one that wakes for a single sample does not have. The queue of its samples, the bus it can be a
//! master of, its test of itself and its motion processor, whose program is
//! the secret of its maker, are not simulated: the run stops there and says
//! so.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

const VCC: Leg = Leg(0);
const GND: Leg = Leg(1);
const INT: Leg = Leg(7);

/// What is set, by its place in `part.json`: around X, which lifts its side Y,
/// around Y, which lowers its side X, and around Z, as on a table, in degrees;
/// then how it is pushed along each, in g, besides its weight.
const TURNS: [usize; 3] = [0, 1, 2];
const PUSHES: [usize; 3] = [3, 4, 5];
const CELSIUS: usize = 6;

/// Its registers, by the names of its map.
const ACCEL_OFFSET: u8 = 0x06;
const GYRO_OFFSET: u8 = 0x13;
const SMPLRT_DIV: u8 = 0x19;
const CONFIG: u8 = 0x1a;
const GYRO_CONFIG: u8 = 0x1b;
const ACCEL_CONFIG: u8 = 0x1c;
const MOT_THR: u8 = 0x1f;
const MOT_DUR: u8 = 0x20;
const FIFO_EN: u8 = 0x23;
const INT_PIN_CFG: u8 = 0x37;
const INT_ENABLE: u8 = 0x38;
const INT_STATUS: u8 = 0x3a;
const SAMPLES: u8 = 0x3b;
const TEMP_OUT: u8 = 0x41;
const GYRO_OUT: u8 = 0x43;
const SIGNAL_PATH_RESET: u8 = 0x68;
const USER_CTRL: u8 = 0x6a;
const PWR_MGMT_1: u8 = 0x6b;
const PWR_MGMT_2: u8 = 0x6c;
const WHO_AM_I: u8 = 0x75;
const LAST: u8 = WHO_AM_I;

/// In `PWR_MGMT_1`.
const RESETS: u8 = 0x80;
const SLEEPS: u8 = 0x40;
const CYCLES: u8 = 0x20;
const NO_TEMP: u8 = 0x08;
/// From one time it wakes by itself to the next, by the two highest bits of
/// `PWR_MGMT_2`, in microseconds.
const NAPS: [u64; 4] = [800_000, 200_000, 50_000, 25_000];
/// In `INT_PIN_CFG`: low when it says something, only pulled low, until it is
/// read, and until anything is.
const LOW: u8 = 0x80;
const OPEN: u8 = 0x40;
const LATCHES: u8 = 0x20;
const ANY_READ: u8 = 0x10;
/// What it says with INT: that it moved, and that there is a sample.
const MOVED: u8 = 0x40;
const SAMPLED: u8 = 0x01;

/// How fast a hand turns it, in degrees a second.
const HAND: f64 = 180.0;
/// For how long INT says that there is a sample.
const PULSE: Span = Span::from_us(50);
/// What its INT is to its supply, or to ground, in ohms.
const OUTPUT: f64 = 50.0;
/// Its board makes this of what it is fed.
const LOGIC: f64 = 3.3;

/// The sensor.
#[derive(Debug)]
pub struct Mpu6050 {
    registers: [u8; LAST as usize + 1],
    /// Where the next byte is read or written, and whether the master has yet
    /// to say it.
    pointer: u8,
    is_told: bool,
    /// The samples as they were when the master called.
    latched: [u8; 14],
    /// Where the hand has it, in degrees.
    pose: [f64; 3],
    /// When it last felt, and what it felt then: g, and degrees a second.
    felt: Time,
    force: [f64; 3],
    spin: [f64; 3],
    /// What it takes for its rest, to feel a movement by, and for how many
    /// milliseconds it has been moving.
    rest: [f64; 3],
    moving: f64,
    /// Since when INT says something, when it does not go on until it is read.
    rang: Option<Time>,
    asked: Asked,
}

impl Mpu6050 {
    /// As it is after a reset: asleep, with nothing measured.
    fn restart(&mut self) {
        self.registers = [0; LAST as usize + 1];
        *self.register(PWR_MGMT_1) = SLEEPS;
        *self.register(WHO_AM_I) = 0x68;
        (self.moving, self.rang) = (0.0, None);
    }

    fn at(&self, register: u8) -> u8 {
        self.registers[usize::from(register)]
    }

    fn register(&mut self, register: u8) -> &mut u8 {
        &mut self.registers[usize::from(register)]
    }

    fn is_asleep(&self) -> bool {
        self.at(PWR_MGMT_1) & SLEEPS != 0
    }

    /// From one of its samples to the next, in microseconds.
    fn period(&self) -> u64 {
        // Told to sleep and wake by itself, it takes one each time it wakes.
        if self.at(PWR_MGMT_1) & CYCLES != 0 {
            return NAPS[usize::from(self.at(PWR_MGMT_2) >> 6)];
        }
        // Its gyroscope goes at 8 kHz with no filter, and at 1 kHz with one.
        let us = if matches!(self.at(CONFIG) & 7, 0 | 7) {
            125
        } else {
            1_000
        };
        us * (u64::from(self.at(SMPLRT_DIV)) + 1)
    }

    /// From one sample that is worked out to the next. What is between two
    /// readings nobody sees: with no one to tell of each, they are as many
    /// together as last a millisecond.
    fn step(&self) -> Span {
        let period = self.period();
        let together = if self.at(INT_ENABLE) == 0 {
            1_000_u64.div_ceil(period)
        } else {
            1
        };
        Span::from_us(period * together)
    }

    /// Takes the samples there are until `at`.
    fn pass(&mut self, bench: &Bench, at: Time) {
        while !self.is_asleep() && at - self.felt >= self.step() {
            let step = self.step();
            self.felt = self.felt + step;
            self.feel(bench, step.as_secs_f64());
            self.measure(bench);
            self.minds(step.as_secs_f64());
        }
        if self.is_asleep() {
            // The hand goes on, and nobody feels it.
            self.turn(bench, (at - self.felt).as_secs_f64());
            self.felt = at;
        }
        if self.rang.is_some_and(|rang| at - rang >= PULSE) {
            self.rang = None;
        }
    }

    /// The hand takes it on for so long. Answers how fast each angle goes.
    fn turn(&mut self, bench: &Bench, seconds: f64) -> [f64; 3] {
        let most = HAND * seconds;
        let mut speeds = [0.0; 3];
        for ((angle, turn), speed) in self.pose.iter_mut().zip(TURNS).zip(&mut speeds) {
            let step = (bench.setting(turn) - *angle).clamp(-most, most);
            *angle += step;
            if seconds > 0.0 {
                *speed = step / seconds;
            }
        }
        speeds
    }

    /// What it feels at the end of so long in the hand.
    fn feel(&mut self, bench: &Bench, seconds: f64) {
        let [around_x, around_y, around_z] = self.turn(bench, seconds);
        let [(sin_x, cos_x), (sin_y, cos_y)] =
            [self.pose[0], self.pose[1]].map(|angle| angle.to_radians().sin_cos());
        // Which way is up, seen from the sensor, and how it turns about its
        // own axes.
        let up = [-sin_y, sin_x * cos_y, cos_x * cos_y];
        for ((force, up), push) in self.force.iter_mut().zip(up).zip(PUSHES) {
            *force = up + bench.setting(push);
        }
        self.spin = [
            around_x - around_z * sin_y,
            around_y * cos_x + around_z * sin_x * cos_y,
            around_z * cos_x * cos_y - around_y * sin_x,
        ];
    }

    /// Puts what it feels in its registers, but for what is told to rest.
    fn measure(&mut self, bench: &Bench) {
        let rests = self.at(PWR_MGMT_2);
        let force = 16_384.0 / f64::from(1_u8 << (self.at(ACCEL_CONFIG) >> 3 & 3));
        let spin = 32_768.0 / 250.0 / f64::from(1_u8 << (self.at(GYRO_CONFIG) >> 3 & 3));
        // What a sketch that measured how far out it is asks it to add: as at
        // 8 g, and at 1,000 degrees a second.
        let offset = |register: u8| {
            let bytes = [self.at(register), self.at(register + 1)];
            f64::from(i16::from_be_bytes(bytes))
        };
        let more_force = [0, 2, 4].map(|n| offset(ACCEL_OFFSET + n) / 4_096.0);
        let more_spin = [0, 2, 4].map(|n| offset(GYRO_OFFSET + n) / 32.768);
        for axis in 0..3_u8 {
            let n = usize::from(axis);
            if rests & 0x20 >> axis == 0 {
                self.put(SAMPLES + 2 * axis, (self.force[n] + more_force[n]) * force);
            }
            if rests & 0x04 >> axis == 0 {
                self.put(GYRO_OUT + 2 * axis, (self.spin[n] + more_spin[n]) * spin);
            }
        }
        if self.at(PWR_MGMT_1) & NO_TEMP == 0 {
            self.put(TEMP_OUT, (bench.setting(CELSIUS) - 36.53) * 340.0);
        }
    }

    /// A number in two registers, at the end of its scale when it is off it.
    fn put(&mut self, register: u8, value: f64) {
        #[allow(clippy::cast_possible_truncation)]
        let [high, low] = (value.round() as i16).to_be_bytes();
        *self.register(register) = high;
        *self.register(register + 1) = low;
    }

    /// Whether it moved: what is left of the force once what does not change
    /// is taken from it, for as long as it was told.
    fn minds(&mut self, seconds: f64) {
        // How slow a change may be to pass for rest, in turns a second.
        let slowest = match self.at(ACCEL_CONFIG) & 7 {
            0 => f64::INFINITY,
            1 => 5.0,
            2 => 2.5,
            3 => 1.25,
            4 => 0.63,
            _ => 0.0,
        };
        let part = (slowest * std::f64::consts::TAU * seconds).min(1.0);
        let mut most = 0.0_f64;
        for (rest, force) in self.rest.iter_mut().zip(self.force) {
            *rest += (force - *rest) * part;
            most = most.max((force - *rest).abs());
        }
        let is_moving = most > f64::from(self.at(MOT_THR)) * 0.002;
        self.moving = if is_moving {
            self.moving + seconds * 1_000.0
        } else {
            0.0
        };
        let moved = is_moving && self.moving >= f64::from(self.at(MOT_DUR));
        let news = SAMPLED | if moved { MOVED } else { 0 };
        *self.register(INT_STATUS) |= news;
        if news & self.at(INT_ENABLE) != 0 {
            self.rang = Some(self.felt);
        }
    }

    /// Writes one of them. Answers why it goes no further, where it does not.
    fn write(&mut self, register: u8, byte: u8) -> Option<&'static str> {
        let not_done = match register {
            0..=0x05 | 0x0c if byte != 0 => "a motion sensor calibrated by its own registers",
            GYRO_CONFIG | ACCEL_CONFIG if byte & 0xe0 != 0 => {
                "a motion sensor asked to test itself"
            }
            FIFO_EN if byte != 0 => "a motion sensor asked to queue its samples",
            USER_CTRL if byte & 0xc0 != 0 => {
                "a motion sensor asked to queue its samples, or for its motion processor"
            }
            USER_CTRL if byte & 0x20 != 0 => "a motion sensor asked to be the master of a bus",
            0x24..=0x36 | 0x63..=0x67 if byte != 0 => {
                "a motion sensor asked to be the master of a bus"
            }
            0x6d..=0x74 => "a motion sensor asked for its motion processor",
            INT_ENABLE if byte & !(MOVED | SAMPLED) != 0 => {
                "a motion sensor asked to tell of more than samples and movement"
            }
            _ => {
                match register {
                    PWR_MGMT_1 if byte & RESETS != 0 => self.restart(),
                    // What is only read, and what makes it forget what it
                    // measured.
                    INT_STATUS..=0x62 | SIGNAL_PATH_RESET | WHO_AM_I => {}
                    _ => *self.register(register) = byte,
                }
                return None;
            }
        };
        Some(not_done)
    }

    /// Whether INT has something to say.
    fn says(&self) -> bool {
        if self.at(INT_PIN_CFG) & LATCHES != 0 {
            return self.at(INT_STATUS) & self.at(INT_ENABLE) != 0;
        }
        self.rang.is_some()
    }

    /// Does with INT what it has to say, and asks to be woken for what is
    /// next: a sample, while it is awake, or the end of what INT says.
    fn plan(&self, bench: &mut Bench) {
        let how = self.at(INT_PIN_CFG);
        match (self.says() != (how & LOW != 0), how & OPEN != 0) {
            (false, _) => bench.pull(INT, GND, OUTPUT),
            (true, true) => bench.let_go(INT),
            (true, false) => {
                let supply = bench.volts(VCC) - bench.volts(GND);
                bench.pull_above(INT, GND, supply.min(LOGIC), OUTPUT);
            }
        }
        if self.is_asleep() {
            bench.sleep();
            return;
        }
        let sample = self.felt + self.step();
        let quiet = self.rang.map(|rang| rang + PULSE);
        bench.wake_at(quiet.map_or(sample, |quiet| quiet.min(sample)));
    }
}

impl Part for Mpu6050 {
    fn new(bench: &mut Bench) -> Self {
        let mut sensor = Self {
            registers: [0; LAST as usize + 1],
            pointer: 0,
            is_told: false,
            latched: [0; 14],
            pose: TURNS.map(|turn| bench.setting(turn)),
            felt: Time::ZERO,
            force: [0.0; 3],
            spin: [0.0; 3],
            rest: [0.0; 3],
            moving: 0.0,
            rang: None,
            asked: Asked::default(),
        };
        sensor.restart();
        sensor
    }

    fn fed(&mut self, bench: &mut Bench, at: Time, _: bool) {
        self.pass(bench, at);
        self.restart();
        (self.pointer, self.is_told) = (0, false);
        self.plan(bench);
    }

    fn called(&mut self, bench: &mut Bench, at: Time, reads: bool) {
        self.pass(bench, at);
        let from = usize::from(SAMPLES);
        self.latched
            .copy_from_slice(&self.registers[from..from + 14]);
        self.is_told = reads;
        if reads {
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
        self.plan(bench);
    }

    fn take(&mut self, bench: &mut Bench, at: Time, byte: u8) -> bool {
        self.pass(bench, at);
        if !self.is_told {
            (self.pointer, self.is_told) = (byte, true);
        } else if self.pointer > LAST {
            return false;
        } else {
            if let Some(why) = self.write(self.pointer, byte) {
                bench.refuse(why);
            }
            self.pointer += 1;
        }
        self.plan(bench);
        true
    }

    fn give(&mut self, bench: &mut Bench, at: Time) -> u8 {
        self.pass(bench, at);
        let register = self.pointer;
        if register > LAST {
            return 0;
        }
        if matches!(register, 0x72..=0x74) {
            bench.refuse("a motion sensor asked for the queue of its samples");
        }
        self.pointer += 1;
        let sample = register.checked_sub(SAMPLES).map(usize::from);
        let latched = sample.and_then(|n| self.latched.get(n)).copied();
        let byte = latched.unwrap_or(self.at(register));
        if register == INT_STATUS || self.at(INT_PIN_CFG) & ANY_READ != 0 {
            *self.register(INT_STATUS) = 0;
        }
        self.plan(bench);
        byte
    }

    fn wake(&mut self, bench: &mut Bench, at: Time) {
        self.pass(bench, at);
        self.plan(bench);
    }
}

part!(Mpu6050);
