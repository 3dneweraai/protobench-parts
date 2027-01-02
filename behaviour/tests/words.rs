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
