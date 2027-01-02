//! An MCP23017, the chip alone with its 28 legs: sixteen more pins, on two
//! wires, in two ports of eight. Each pin gives and takes as much as one of an
//! Arduino, reads with or without a pull-up, and can tell of a change.

use protobench_part::{Asked, Bench, Leg, Part, Time, part};

/// The first pin of each port, A and B: the others follow.
const PORTS: [usize; 2] = [20, 0];
/// The leg by which each tells of a change.
const BELLS: [Leg; 2] = [Leg(19), Leg(18)];
const VDD: Leg = Leg(8);
const VSS: Leg = Leg(9);
const RESET: Leg = Leg(17);
/// What a pin is like while it gives, in ohms, and its pull-up.
const GIVES: f64 = 40.0;
const PULLS: f64 = 100_000.0;

/// The registers of each port, in their order.
const READS: usize = 0;
const TURNED: usize = 1;
const TELLS: usize = 2;
const USUAL: usize = 3;
const BY_USUAL: usize = 4;
const CONFIG: usize = 5;
const PULLED: usize = 6;
const TOLD: usize = 7;
const CAUGHT: usize = 8;
const PORT: usize = 9;
const LATCH: usize = 10;
const COUNT: usize = 11;
/// In the configuration: each port has its registers together; both legs tell
/// of both ports; the register stays the same from byte to byte; the legs that
/// tell are only pulled low; and they tell by being high.
const APART: u8 = 1 << 7;
const MIRROR: u8 = 1 << 6;
const STAYS: u8 = 1 << 5;
const OPEN: u8 = 1 << 2;
const HIGH: u8 = 1 << 1;

/// The chip.
#[derive(Debug)]
pub struct Mcp23017 {
    /// The registers of each port. The configuration is one, kept in the
    /// first.
    ports: [[u8; COUNT]; 2],
    /// How the pins were when one of them last moved.
    were: [u8; 2],
    pointer: u8,
    is_told: bool,
    asked: Asked,
}

fn pin(port: usize, bit: usize) -> Leg {
    Leg(PORTS[port] + bit)
}

impl Mcp23017 {
    fn fresh() -> Self {
        let mut port = [0; COUNT];
        port[READS] = 0xff;
        Self {
            ports: [port; 2],
            were: [0; 2],
            pointer: 0,
            is_told: false,
            asked: Asked::default(),
        }
    }

    fn config(&self) -> u8 {
        self.ports[0][CONFIG]
    }

    /// Whether it is held still by its RESET leg, which nothing in it pulls
    /// up.
    fn is_held(bench: &Bench) -> bool {
        !bench.is_high(RESET)
    }

    fn levels(bench: &Bench, port: usize) -> u8 {
        let is_high = |bit| u8::from(bench.is_high(pin(port, bit))) << bit;
        (0..8).fold(0, |all, bit| all | is_high(bit))
    }

    /// What a register of a port says now.
    fn says(&self, bench: &Bench, port: usize) -> u8 {
        Self::levels(bench, port) ^ self.ports[port][TURNED]
    }

    /// Which register of which port an address is, if there is one.
    fn at(&self) -> Option<(usize, usize)> {
        let at = usize::from(self.pointer);
        let (port, register) = if self.config() & APART == 0 {
            (at & 1, at >> 1)
        } else {
            (at >> 4, at & 0xf)
        };
        (port < 2 && register < COUNT).then_some((port, register))
    }

    /// Goes to the next, after the last to the first. Told to stay, it goes
    /// from the one of a port to the same of the other and back, if they are
    /// side by side.
    fn next(&mut self) {
        let is_apart = self.config() & APART != 0;
        if self.config() & STAYS != 0 {
            self.pointer ^= u8::from(!is_apart);
            return;
        }
        self.pointer = match self.pointer {
            0x0a if is_apart => 0x10,
            0x1a if is_apart => 0,
            0x15 if !is_apart => 0,
            at => at.wrapping_add(1),
        };
    }

    fn drive(&self, bench: &mut Bench) {
        for (port, registers) in self.ports.iter().enumerate() {
            for bit in 0..8 {
                let is = |register: usize| registers[register] >> bit & 1 == 1;
                match (is(READS), is(LATCH), is(PULLED)) {
                    (false, true, _) => bench.pull(pin(port, bit), VDD, GIVES),
                    (false, false, _) => bench.pull(pin(port, bit), VSS, GIVES),
                    (true, _, true) => bench.pull(pin(port, bit), VDD, PULLS),
                    (true, _, false) => bench.let_go(pin(port, bit)),
                }
            }
        }
    }

    fn ring(&self, bench: &mut Bench) {
        let tells = self.ports.map(|port| port[TOLD] != 0);
        let both = tells[0] || tells[1];
        for (bell, tells) in BELLS.into_iter().zip(tells) {
            let tells = if self.config() & MIRROR == 0 {
                tells
            } else {
                both
            };
            if self.config() & OPEN != 0 {
                if tells {
                    bench.pull(bell, VSS, GIVES);
                } else {
                    bench.let_go(bell);
                }
            } else if tells == (self.config() & HIGH != 0) {
                bench.pull(bell, VDD, GIVES);
            } else {
                bench.pull(bell, VSS, GIVES);
            }
        }
    }

    /// Looks for what it has to tell of: a pin that moved, or one that is not
    /// as it usually is. What it tells of stays until somebody reads it.
    fn look(&mut self, bench: &mut Bench) {
        for port in 0..2 {
            let now = Self::levels(bench, port);
            let moved = now ^ std::mem::replace(&mut self.were[port], now);
            let registers = &self.ports[port];
            let (tells, by_usual) = (registers[TELLS], registers[BY_USUAL]);
            let unusual = (now ^ registers[USUAL]) & by_usual;
            let told = (moved & !by_usual | unusual) & tells;
            if registers[TOLD] == 0 && told != 0 {
                let says = self.says(bench, port);
                (self.ports[port][TOLD], self.ports[port][CAUGHT]) = (told, says);
            }
        }
        self.ring(bench);
    }

    /// Begins again, as it does when power comes and when RESET is low.
    fn restart(&mut self, bench: &mut Bench) {
        let asked = std::mem::take(&mut self.asked);
        *self = Self {
            asked,
            ..Self::fresh()
        };
        self.drive(bench);
        self.were = [0, 1].map(|port| Self::levels(bench, port));
        self.ring(bench);
    }

    fn write(&mut self, bench: &mut Bench, byte: u8) {
        let Some((port, register)) = self.at() else {
            return;
        };
        match register {
            // It is one, at two addresses, and its first bit is not there.
            CONFIG => self.ports[0][CONFIG] = byte & 0xfe,
            TOLD | CAUGHT => {}
            PORT => self.ports[port][LATCH] = byte,
            _ => self.ports[port][register] = byte,
        }
        self.drive(bench);
        self.look(bench);
    }
}

impl Part for Mcp23017 {
    fn new(_: &mut Bench) -> Self {
        Self::fresh()
    }

    fn fed(&mut self, bench: &mut Bench, _: Time, is_fed: bool) {
        self.restart(bench);
        if !is_fed {
            for bell in BELLS {
                bench.let_go(bell);
            }
        }
    }

    fn heard(&mut self, bench: &mut Bench, _: Time) {
        if Self::is_held(bench) {
            self.restart(bench);
        } else {
            self.look(bench);
        }
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        self.is_told = false;
        if reads && !Self::is_held(bench) {
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    fn take(&mut self, bench: &mut Bench, _: Time, byte: u8) -> bool {
        if Self::is_held(bench) {
            return false;
        }
        if std::mem::replace(&mut self.is_told, true) {
            self.write(bench, byte);
            self.next();
        } else {
            self.pointer = byte;
        }
        true
    }

    fn give(&mut self, bench: &mut Bench, _: Time) -> u8 {
        if Self::is_held(bench) {
            return 0xff;
        }
        let Some((port, register)) = self.at() else {
            self.next();
            return 0;
        };
        let byte = match register {
            CONFIG => self.config(),
            PORT => self.says(bench, port),
            _ => self.ports[port][register],
        };
        if register == PORT || register == CAUGHT {
            self.ports[port][TOLD] = 0;
            self.look(bench);
        }
        self.next();
        byte
    }
}

part!(Mcp23017);
