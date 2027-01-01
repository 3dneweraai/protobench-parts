//! The knob that clicks, quarter of a click by quarter.

use behaviour::package;
use protobench_contracts::Span;
use protobench_parts::Works;

/// How long a hand takes for a quarter of a click.
const QUARTER: Span = Span::from_ms(4);

/// An encoder, and how its two contacts were last told to be.
struct Turned {
    works: Box<dyn Works>,
    contacts: [bool; 2],
}

impl Turned {
    fn new(click: i32) -> Self {
        let works = protobench_parts::works(package("encoder"), &[("position", f64::from(click))]);
        Self {
            works: works.unwrap().unwrap(),
            contacts: [false; 2],
        }
    }

    fn turn_to(&mut self, click: i32) {
        self.works.set(&[("position", f64::from(click))]).unwrap();
    }

    /// Time goes by. Whether a contact changed.
    fn pass(&mut self, span: Span) -> bool {
        let mut now = Vec::new();
        self.works.pass(span, 0.0, &mut now).unwrap();
        for (branch, ohms) in &now {
            self.contacts[branch - 2] = *ohms < 1.0;
        }
        !now.is_empty()
    }

    fn contacts(&self) -> [bool; 2] {
        self.contacts
    }

    fn knob(&self) -> protobench_parts::Knob {
        self.works.knob().unwrap()
    }

    fn click(&self) -> i32 {
        i32::try_from(self.knob().click()).unwrap()
    }

    fn is_turning(&self) -> bool {
        self.knob().is_turning()
    }

    fn degrees(&self) -> f64 {
        self.works.moves().angle
    }
}

/// What the contacts do, quarter by quarter, until the knob rests.
fn turned(knob: &mut Turned) -> Vec<[bool; 2]> {
    let mut seen = Vec::new();
    while knob.is_turning() {
        assert!(knob.pass(QUARTER));
        seen.push(knob.contacts());
    }
    seen
}

const OPEN: [bool; 2] = [false, false];
const A: [bool; 2] = [true, false];
const BOTH: [bool; 2] = [true, true];
const B: [bool; 2] = [false, true];

#[test]
fn at_rest_in_a_click_both_contacts_are_open() {
    for click in [-41, -1, 0, 1, 7, 20] {
        let mut knob = Turned::new(click);
        assert_eq!(knob.contacts(), OPEN, "{click}");
        assert!(!knob.is_turning());
        assert!(!knob.pass(Span::from_ms(100)));
        assert_eq!(knob.contacts(), OPEN, "{click}");
    }
}

#[test]
fn clockwise_a_closes_first_and_the_other_way_b_does() {
    let mut knob = Turned::new(0);
    knob.turn_to(2);
    assert_eq!(turned(&mut knob), [A, BOTH, B, OPEN, A, BOTH, B, OPEN]);
    assert_eq!(knob.click(), 2);
    knob.turn_to(1);
    assert_eq!(turned(&mut knob), [B, BOTH, A, OPEN]);
    knob.turn_to(-1);
    assert_eq!(turned(&mut knob), [B, BOTH, A, OPEN, B, BOTH, A, OPEN]);
    assert_eq!(knob.click(), -1);
}

#[test]
fn only_one_contact_changes_at_a_time() {
    let mut knob = Turned::new(3);
    knob.turn_to(-4);
    let mut last = knob.contacts();
    for now in turned(&mut knob) {
        let changed = (0..2).filter(|n| now[*n] != last[*n]).count();
        assert_eq!(changed, 1, "{last:?} to {now:?}");
        last = now;
    }
}

#[test]
fn a_click_takes_four_quarters_of_four_milliseconds() {
    let mut knob = Turned::new(0);
    knob.turn_to(1);
    // Nothing for 3 ms, and at the fourth A closes.
    assert!(!knob.pass(Span::from_ms(3)));
    assert_eq!(knob.contacts(), OPEN);
    assert!(knob.pass(Span::from_ms(1)));
    assert_eq!(knob.contacts(), A);
    // However time is cut, a click is over 16 ms after it began.
    for _ in 0..11 {
        knob.pass(Span::from_ms(1));
    }
    assert_eq!((knob.contacts(), knob.is_turning()), (B, true));
    assert!(knob.pass(Span::from_ms(1)));
    assert_eq!((knob.contacts(), knob.is_turning()), (OPEN, false));
}

#[test]
fn a_hand_that_changes_its_mind_turns_back_from_where_it_is() {
    let mut knob = Turned::new(0);
    knob.turn_to(5);
    assert!(knob.pass(Span::from_ms(8)));
    assert_eq!(knob.contacts(), BOTH);
    // Half a click in, and back: B never closed alone, so it went
    // nowhere.
    knob.turn_to(0);
    assert_eq!(turned(&mut knob), [A, OPEN]);
    assert_eq!(knob.click(), 0);
}

#[test]
fn a_whole_turn_is_twenty_clicks() {
    let mut knob = Turned::new(0);
    knob.turn_to(20);
    assert_eq!(turned(&mut knob).len(), 80);
    assert!((knob.degrees() - 360.0).abs() < 1e-9);
    assert!((Turned::new(-5).degrees() + 90.0).abs() < 1e-9);
}

#[test]
fn a_long_stretch_of_time_moves_it_all_the_way_and_no_further() {
    let mut knob = Turned::new(0);
    knob.turn_to(3);
    assert!(knob.pass(Span::from_ms(1_000)));
    assert_eq!((knob.click(), knob.contacts()), (3, OPEN));
    // What was left over is not kept for the next turn.
    knob.turn_to(4);
    assert!(!knob.pass(Span::from_ms(3)));
}
