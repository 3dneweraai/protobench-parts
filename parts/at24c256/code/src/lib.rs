//! An AT24C256, the chip alone with its 8 legs: 32 KB that are still there
//! after the power goes, read and written by their place.
//!
//! It takes up to 64 bytes at once, all of one page, and only then writes them,
//! for which it needs 5 ms. Meanwhile it does not answer at its own address,
//! and that is how a library knows that it is done.

use protobench_part::{Asked, Bench, Leg, Part, Span, Time, part};

const WP: Leg = Leg(6);
const SIZE: usize = 32_768;
const PAGE: usize = 64;
/// How long it writes: the most that its maker lets it take.
const WRITES: Span = Span::from_ms(5);

/// The memory.
#[derive(Debug)]
pub struct At24c256 {
    /// What it keeps, every bit the other way around: one out of its box reads
    /// 0xFF all over, and is all zeros here, which cost nothing to keep.
    kept: Vec<u8>,
    /// The place that is read or written next.
    place: usize,
    /// How many bytes came since it was called: the first two are the place.
    came: usize,
    /// What came to be written in a page, and a bit for each that did.
    page: [u8; PAGE],
    fresh: u64,
    /// When it is done writing.
    done: Time,
    asked: Asked,
}

impl At24c256 {
    /// Writes what came, if it may.
    fn keep(&mut self, bench: &Bench, at: Time) {
        let fresh = std::mem::take(&mut self.fresh);
        // Held high, WP has it take all and write nothing.
        if fresh == 0 || bench.is_high(WP) {
            return;
        }
        let first = self.place / PAGE * PAGE;
        for (n, byte) in self.page.iter().enumerate() {
            if fresh >> n & 1 == 1 {
                self.kept[first + n] = !byte;
            }
        }
        self.done = at + WRITES;
    }
}

impl Part for At24c256 {
    fn new(_: &mut Bench) -> Self {
        Self {
            kept: vec![0; SIZE],
            place: 0,
            came: 0,
            page: [0; PAGE],
            fresh: 0,
            done: Time::default(),
            asked: Asked::default(),
        }
    }

    fn fed(&mut self, _: &mut Bench, _: Time, _: bool) {
        // What it keeps is kept, and what it was being told is not.
        (self.place, self.came, self.fresh) = (0, 0, 0);
        self.done = Time::default();
    }

    fn answers(&mut self, _: &mut Bench, at: Time, _: bool) -> bool {
        at >= self.done
    }

    fn called(&mut self, bench: &mut Bench, _: Time, reads: bool) {
        // What came and was not ended by a STOP is not written.
        (self.came, self.fresh) = (0, 0);
        if reads {
            self.asked.answered = self.asked.answered.saturating_add(1);
            bench.show(&self.asked);
        }
    }

    fn take(&mut self, _: &mut Bench, _: Time, byte: u8) -> bool {
        match self.came {
            0 => self.place = usize::from(byte & 0x7f) << 8,
            1 => self.place |= usize::from(byte),
            _ => {
                let within = self.place % PAGE;
                self.page[within] = byte;
                self.fresh |= 1 << within;
                // Past the end of the page it goes on at its beginning.
                self.place = self.place - within + (within + 1) % PAGE;
            }
        }
        self.came = self.came.saturating_add(1);
        true
    }

    fn give(&mut self, _: &mut Bench, _: Time) -> u8 {
        let byte = !self.kept[self.place];
        self.place = (self.place + 1) % SIZE;
        byte
    }

    fn released(&mut self, bench: &mut Bench, at: Time) {
        self.keep(bench, at);
    }
}

part!(At24c256, answers);
