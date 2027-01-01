use super::*;

const SMALL: Chip = Chip {
    across: 128,
    down: 160,
    begins_at_the_top: false,
    is_blue_first: false,
    has_12_bits: true,
};
const LARGE: Chip = Chip {
    across: 240,
    down: 320,
    begins_at_the_top: true,
    is_blue_first: true,
    has_12_bits: false,
};
const RED: u16 = 0xf800;
const BLUE: u16 = 0x001f;
const WHITE: u16 = 0xffff;

/// A display and the time on it.
struct Table {
    tft: Tft,
    bench: Bench,
    at: Time,
}

impl Table {
    /// One with power, out of its reset, and nothing else.
    fn of(chip: Chip) -> Self {
        let mut table = Self {
            tft: Tft::new(chip),
            bench: Bench::new(),
            at: Time::ZERO,
        };
        table.tft.fed(&mut table.bench, table.at, false);
        table.wait(1);
        table.tft.held(table.at, false);
        table.wait(150);
        table
    }

    /// One a library woke, for colors of 16 bits, the right way up, black.
    fn awake() -> Self {
        let mut table = Self::of(SMALL);
        table.send(0x11, &[]);
        table.wait(120);
        table.send(0x3a, &[0x05]);
        table.send(0x36, &[0xc0]);
        table.window([0, 127], [0, 159]);
        table.send(0x2c, &vec![0; 2 * 128 * 160]);
        table.send(0x29, &[]);
        table
    }

    fn wait(&mut self, ms: u64) {
        self.at = self.at + Span::from_ms(ms);
    }

    fn send(&mut self, command: u8, data: &[u8]) {
        self.tft.take(&mut self.bench, self.at, command, false);
        for byte in data {
            self.tft.take(&mut self.bench, self.at, *byte, true);
        }
    }

    fn window(&mut self, across: [u8; 2], down: [u8; 2]) {
        self.send(0x2a, &[0, across[0], 0, across[1]]);
        self.send(0x2b, &[0, down[0], 0, down[1]]);
    }

    fn is_on(&self) -> bool {
        self.tft.looks.is_on
    }

    /// The dots that are not black, by where they are, and their color.
    fn lit(&mut self) -> Vec<(usize, usize, u16)> {
        let across = usize::from(self.tft.chip.across);
        let dots = self.tft.picture.dots().iter().enumerate();
        dots.filter(|(_, color)| **color != 0)
            .map(|(n, color)| (n % across, n / across, *color))
            .collect()
    }
}

/// What everybody sees who forgot to start it.
#[test]
fn it_shows_nothing_until_it_is_woken_and_told_to() {
    let mut table = Table::of(SMALL);
    assert!(!table.is_on());
    table.send(0x29, &[]);
    assert!(!table.is_on());
    table.send(0x11, &[]);
    // Awake, it shows what its memory came with.
    assert!(table.is_on());
    let mut seen = table.tft.picture.dots()[..100].to_vec();
    seen.dedup();
    assert!(seen.len() > 90);
    table.wait(120);
    table.send(0x28, &[]);
    assert!(!table.is_on());
}

#[test]
fn a_window_is_filled_dot_after_dot_and_begins_again() {
    let mut table = Table::awake();
    assert_eq!(table.lit(), []);
    table.window([10, 11], [20, 21]);
    table.send(0x2c, &[0xf8, 0x00, 0x00, 0x1f, 0xff, 0xff]);
    let told = [(10, 20, RED), (11, 20, BLUE), (10, 21, WHITE)];
    assert_eq!(table.lit(), told);
    // The fourth, and the first again.
    table.send(0x2c, &[0, 0, 0, 0, 0, 0, 0xff, 0xff, 0xf8, 0x00]);
    assert_eq!(table.lit(), [(10, 20, RED), (11, 21, WHITE)]);
    // Past its edge there is nothing to fill.
    table.window([127, 128], [159, 159]);
    table.send(0x2c, &[0x00, 0x1f, 0xf8, 0x00]);
    assert_eq!(table.lit()[2..], [(127, 159, BLUE)]);
}

/// The four ways up of the library, by the first dot of a line and its next.
#[test]
fn it_is_turned_by_the_way_it_goes_through_its_memory() {
    for (turns, first, next) in [
        (0xc0, (0, 0), (1, 0)),
        (0xa0, (127, 0), (127, 1)),
        (0x00, (127, 159), (126, 159)),
        (0x60, (0, 159), (0, 158)),
    ] {
        let mut table = Table::awake();
        table.send(0x36, &[turns]);
        table.window([0, 1], [0, 0]);
        table.send(0x2c, &[0xf8, 0x00, 0x00, 0x1f]);
        let mut told = [(first.0, first.1, RED), (next.0, next.1, BLUE)];
        told.sort_by_key(|(x, y, _)| (*y, *x));
        assert_eq!(table.lit(), told, "{turns:#x}");
    }
}

#[test]
fn a_color_has_as_many_bits_as_it_is_told() {
    for (depth, sent, told) in [
        (0x05, &[0xfc, 0x10, 0x04, 0x1f][..], [0xfc10, 0x041f]),
        (0x03, &[0xf8, 0x80, 0x8f], [0xfc51, 0x045f]),
        (
            0x06,
            &[0xff, 0x82, 0x83, 0x03, 0x82, 0xfc],
            [0xfc10, 0x041f],
        ),
    ] {
        let mut table = Table::awake();
        table.send(0x3a, &[depth]);
        table.window([0, 1], [0, 0]);
        table.send(0x2c, sent);
        let [first, next] = told;
        assert_eq!(table.lit(), [(0, 0, first), (1, 0, next)], "{depth}");
    }
}

#[test]
fn colors_are_turned_over_and_swapped_without_being_sent_again() {
    let mut table = Table::awake();
    let on = Looks {
        is_on: true,
        ..Looks::default()
    };
    assert_eq!(table.tft.looks, on);
    for (command, data, told) in [
        (
            0x36,
            &[0xc8][..],
            Looks {
                is_swapped: true,
                ..on
            },
        ),
        (0x36, &[0xc0], on),
        (
            0x21,
            &[],
            Looks {
                is_opposite: true,
                ..on
            },
        ),
        (0x20, &[], on),
        (
            0x39,
            &[],
            Looks {
                is_coarse: true,
                ..on
            },
        ),
        (0x38, &[], on),
    ] {
        table.send(command, data);
        assert_eq!(table.tft.looks, told, "{command:#x}");
    }
}

/// A sketch that does not wait for it talks to nobody.
#[test]
fn after_a_reset_it_hears_nothing_for_a_while_and_keeps_its_memory() {
    let mut table = Table::awake();
    table.window([5, 5], [6, 6]);
    table.send(0x2c, &[0xff, 0xff]);
    table.send(0x01, &[]);
    assert!(!table.is_on());
    table.wait(119);
    table.send(0x11, &[]);
    table.send(0x29, &[]);
    assert!(!table.is_on());
    table.wait(1);
    table.send(0x11, &[]);
    table.wait(5);
    table.send(0x29, &[]);
    assert!(table.is_on());
    assert_eq!(table.lit().len(), 1);

    // By its leg too, if it is long enough.
    for (us, is_on) in [(9, true), (10, false)] {
        let end = table.at + Span::from_us(us);
        table.tft.held(table.at, true);
        table.tft.held(end, false);
        assert_eq!(table.is_on(), is_on, "{us}");
        table.wait(1);
    }
}

#[test]
fn held_in_reset_it_hears_nothing() {
    let mut table = Table::of(SMALL);
    table.tft.held(table.at, true);
    table.wait(500);
    table.send(0x11, &[]);
    table.wait(120);
    table.send(0x29, &[]);
    assert!(!table.is_on());
}

/// An ILI9341, which has its rows from the top and its blue first, by the
/// four ways up of its library.
#[test]
fn the_larger_one_is_told_the_same_and_turned_its_own_way() {
    for (turns, first, next) in [
        (0x48, (0, 0), (1, 0)),
        (0x28, (239, 0), (239, 1)),
        (0x88, (239, 319), (238, 319)),
        (0xe8, (0, 319), (0, 318)),
    ] {
        let mut table = Table::of(LARGE);
        table.send(0x11, &[]);
        table.wait(120);
        // Colors of 12 bits it does not have: nothing is drawn.
        table.send(0x3a, &[0x53]);
        table.send(0x29, &[]);
        let noise = table.lit();
        table.send(0x2c, &[0; 30]);
        assert_eq!(table.lit(), noise);
        assert!(table.tft.looks.is_swapped);
        // The whole glass, as wide as it is, in black.
        table.send(0x3a, &[0x55]);
        table.send(0x2c, &vec![0; 2 * 240 * 320]);
        assert_eq!(table.lit(), []);
        table.send(0x36, &[turns]);
        assert!(!table.tft.looks.is_swapped);
        table.window([0, 1], [0, 0]);
        table.send(0x2c, &[0xf8, 0x00, 0x00, 0x1f]);
        let mut told = [(first.0, first.1, RED), (next.0, next.1, BLUE)];
        told.sort_by_key(|(x, y, _)| (*y, *x));
        assert_eq!(table.lit(), told, "{turns:#x}");
    }
}

#[test]
fn a_light_that_goes_on_and_off_fast_is_dim_and_steady() {
    let mut table = Table::of(SMALL);
    let mut seen = Vec::new();
    for n in 0..400 {
        let volts = if n % 2 == 0 { 3.3 } else { 0.0 };
        let span = Span::from_us(500);
        table.tft.lights(&mut table.bench, span, volts);
        seen.push(table.tft.light);
    }
    assert!(seen[300..].iter().all(|light| (0.45..0.55).contains(light)));
    for _ in 0..200 {
        table.tft.lights(&mut table.bench, Span::from_ms(1), 5.0);
    }
    assert!(table.tft.light > 0.999);
}
