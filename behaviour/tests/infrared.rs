//! The receiver of infrared light, by what comes out of it as the buttons of
//! its remote are pressed.

use behaviour::{Coded, package};
use protobench_contracts::{Drive, Engine, Input, Output, PinId, Span, Stop, Time, Volt};

const ID: &str = "infrared";
const GND: PinId = PinId(1);
const VCC: PinId = PinId(2);

/// A receiver that is fed, and when its output changed, in microseconds, and
/// whether it is high from then on.
struct Desk {
    eye: Coded,
    changes: Vec<(f64, bool)>,
}

fn feeds(pin: PinId, volts: f64) -> Input {
    let voltage = Some(Volt(volts));
    Input::Pin { pin, voltage }
}

impl Desk {
    fn new() -> Self {
        let mut eye = Coded::new(ID, &[]);
        for (pin, volts) in [(GND, 0.0), (VCC, 5.0)] {
            eye.apply(Time::ZERO, feeds(pin, volts)).unwrap();
        }
        let changes = Vec::new();
        let mut desk = Self { eye, changes };
        desk.run(1);
        assert_eq!(desk.changes, [(0.0, true)]);
        desk.changes.clear();
        desk
    }

    fn press(&mut self, key: &str, is_down: bool) {
        self.eye.press(ID, key, is_down);
    }

    fn run(&mut self, ms: u64) {
        let until = self.eye.now() + Span::from_ms(ms);
        let mut out = Vec::new();
        while self.eye.advance(until, &mut out).unwrap() != Stop::Deadline {
            let at = (self.eye.now() - Time::ZERO).as_secs_f64() * 1e6;
            for output in out.drain(..) {
                let Output::Drive {
                    drive: Drive::Source { voltage, .. },
                    ..
                } = output
                else {
                    continue;
                };
                self.changes.push((at, voltage.0 > 2.5));
            }
        }
    }

    /// How long each level lasted, the light first, until the last flash.
    fn lasted(&self) -> Vec<f64> {
        let ends = self.changes.iter().skip(1);
        let pairs = self.changes.iter().zip(ends);
        pairs.map(|(from, to)| to.0 - from.0).collect()
    }
}

/// The word a sketch gets, as the code of the remote tells to read it.
fn word(lasted: &[f64]) -> u32 {
    let near = |is: f64, told: f64| (is - told).abs() < 0.1;
    assert!(near(lasted[0], 9_000.0) && near(lasted[1], 4_500.0));
    let bits = lasted[2..].as_chunks::<2>().0;
    assert_eq!(bits.len(), 32);
    bits.iter().rev().fold(0, |word, [flash, dark]| {
        assert!(near(*flash, 562.5), "{flash}");
        assert!(near(*dark, 562.5) || near(*dark, 1_687.5), "{dark}");
        word << 1 | u32::from(*dark > 1_000.0)
    })
}

#[test]
fn a_button_is_one_word_and_then_still_while_it_is_held() {
    let mut desk = Desk::new();
    desk.press("CH-", true);
    desk.run(100);
    // Its address and what undoes it, the button and what undoes it.
    assert_eq!(word(&desk.lasted()[..66]), 0xba45_ff00);
    let began = desk.changes[0].0;
    desk.run(150);
    desk.press("CH-", false);
    desk.run(500);
    let still: Vec<f64> = desk.changes[68..]
        .iter()
        .map(|(at, _)| at - began)
        .collect();
    let one = [0.0, 9_000.0, 11_250.0, 11_812.5];
    let told: Vec<f64> = [108_000.0, 216_000.0]
        .into_iter()
        .flat_map(|from| one.map(|at| at + from))
        .collect();
    assert_eq!(still.len(), told.len());
    let near = still.iter().zip(&told).all(|(a, b)| (a - b).abs() < 0.1);
    assert!(near, "{still:?}");
}

#[test]
fn one_that_is_only_touched_is_sent_once_and_another_after_it() {
    let mut desk = Desk::new();
    desk.press("1", true);
    desk.press("1", false);
    desk.run(50);
    // In the middle of the first word: it waits for its turn.
    desk.press("2", true);
    desk.press("2", false);
    desk.run(500);
    assert_eq!(desk.changes.len(), 2 * 68);
    let lasted = desk.lasted();
    assert_eq!(word(&lasted[..66]).to_le_bytes()[2], 0x0c);
    assert_eq!(word(&lasted[68..68 + 66]).to_le_bytes()[2], 0x18);
}

/// What `note` in its guide says of each button, which is also what the
/// assistant goes by, is what it sends.
#[test]
fn every_button_sends_what_its_guide_says() {
    let package = package(ID);
    let note = &package.guide.note;
    assert_eq!(package.keys.len(), 21);
    for name in &package.keys.names {
        let mut desk = Desk::new();
        desk.press(name, true);
        desk.press(name, false);
        desk.run(100);
        let [address, not_address, command, not_command] = word(&desk.lasted()[..66]).to_le_bytes();
        assert_eq!((address, not_address), (0x00, 0xff));
        assert_eq!(command, !not_command);
        let told = format!(" {name} 0x{command:02X}");
        assert!(note.contains(&told), "{told}");
    }
}

/// With no light and no power there is nothing on its output, and a word that
/// began goes on behind it: the remote has a battery of its own.
#[test]
fn the_remote_goes_on_while_the_receiver_is_off() {
    let mut desk = Desk::new();
    desk.press("5", true);
    desk.run(5);
    let now = desk.eye.now();
    desk.eye.apply(now, feeds(VCC, 0.0)).unwrap();
    desk.changes.clear();
    desk.run(200);
    assert_eq!(desk.changes, []);
    let now = desk.eye.now();
    desk.eye.apply(now, feeds(VCC, 5.0)).unwrap();
    desk.run(200);
    desk.press("5", false);
    // Only the words that say it is still held.
    let lights = desk
        .lasted()
        .into_iter()
        .filter(|us| (*us - 9_000.0).abs() < 0.1);
    assert!((1..=2).contains(&lights.count()));
    assert!(desk.changes.len() < 20, "{:?}", desk.changes);
}

#[test]
fn a_state_is_gone_back_to_exactly_in_the_middle_of_a_word() {
    let mut desk = Desk::new();
    desk.press("0", true);
    desk.run(30);
    let mut kept = Vec::new();
    desk.eye.snapshot(&mut kept).unwrap();
    desk.changes.clear();
    desk.run(300);
    let once = std::mem::take(&mut desk.changes);
    desk.press("0", false);
    desk.eye.rewind(&mut &kept[..]).unwrap();
    desk.run(300);
    assert_eq!(desk.changes, once);
}
