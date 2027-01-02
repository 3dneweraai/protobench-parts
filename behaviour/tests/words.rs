//! What a part says of itself fits where Protobench shows it.

use std::{fs, path::Path};

use serde_json::Value;

/// The short name is under a small picture, and is cut where there is no more
/// room for it.
#[test]
fn a_short_name_has_eight_letters_at_most() {
    let parts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../parts");
    let mut long = Vec::new();
    for part in fs::read_dir(parts).unwrap() {
        let guide = part.unwrap().path().join("guide.json");
        let guide: Value = serde_json::from_str(&fs::read_to_string(guide).unwrap()).unwrap();
        let both = match &guide["short"] {
            Value::Array(both) => both.clone(),
            one => vec![one.clone()],
        };
        let names = both.iter().filter_map(Value::as_str);
        // A value, such as that of a resistor, takes the place of its name.
        let told = names.filter(|name| !name.contains('{') && name.chars().count() > 8);
        long.extend(told.map(str::to_owned));
    }
    assert!(long.is_empty(), "{long:?}");
}

/// A text in both languages, which is written once where they are the same.
fn both(told: &Value) -> Vec<&str> {
    let both = told
        .as_array()
        .map_or(vec![told], |both| both.iter().collect());
    both.into_iter().filter_map(Value::as_str).collect()
}

/// The card of a part has room for so much, in either language, and its sketch
/// is read there at once, with no line that goes past the side.
#[test]
fn the_card_of_a_part_has_room_for_what_is_told_of_it() {
    let parts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../parts");
    let mut wrong = Vec::new();
    for part in fs::read_dir(parts).unwrap() {
        let folder = part.unwrap().path();
        let part = folder.file_name().unwrap().to_string_lossy().into_owned();
        let guide = fs::read_to_string(folder.join("guide.json")).unwrap();
        let guide: Value = serde_json::from_str(&guide).unwrap();
        let mut fits = |what: &str, told: &str, least: usize, most: usize| {
            let long = told.chars().count();
            if !(least..=most).contains(&long) {
                wrong.push(format!(
                    "{part}: {what} has {long}, of {least} to {most}: {told}"
                ));
            }
        };
        for told in both(&guide["what"]) {
            fits("`what`", told, 60, 230);
            // What it is, and then what it is used for.
            let sentences = if told.ends_with('.') && told.contains(". ") {
                "two"
            } else {
                ""
            };
            fits("two sentences of `what`", sentences, 3, 3);
        }
        for told in both(&guide["how"]) {
            fits("`how`", told, 60, 460);
        }
        let facts = guide["facts"].as_array().unwrap();
        fits("the number of `facts`", &"x".repeat(facts.len()), 3, 6);
        for told in facts.iter().flat_map(both) {
            fits("one of `facts`", told, 2, 30);
        }
        for other in guide["goes_with"].as_array().into_iter().flatten() {
            for told in both(&other["why"]) {
                fits("a `why` of `goes_with`", told, 4, 46);
            }
        }
        let sketch = fs::read_to_string(folder.join("practice.ino")).unwrap();
        for line in sketch.lines() {
            fits("a line of `practice.ino`", line, 0, 46);
        }
        let says = |line: &&str| !matches!(line.trim(), "" | "}" | "void loop() {}");
        let lines = sketch.lines().filter(says).count();
        fits("the lines of `practice.ino`", &"x".repeat(lines), 1, 11);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
