//! Parts on a breadboard, with a board that runs a real sketch: each project in
//! the `tests` of a part, with the scenarios of the same name beside it. What a
//! scenario says is in `docs/scenarios.md` of Protobench.
//!
//! The sketch is the `.ino` beside them, and what runs is the `.hex` that
//! `sketches.sh` made of it.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
    thread,
};

use protobench_engine_avr::parse_hex;
use protobench_library::{pack_folder, shelve};
use protobench_project::{Pick, Project};
use protobench_scenario::{read, run};
use serde_json::{Value, json};

const ENGLISH: Pick = |english, _| english;
/// What the library of these folders is called here, for the one that comes
/// with Protobench is another version of it.
const THIS: &str = "this/library";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The files that end so in the `tests` of all parts, without that end.
fn tests(end: &str) -> BTreeSet<PathBuf> {
    let parts = fs::read_dir(root().join("parts")).unwrap();
    let folders = parts.map(|part| part.unwrap().path().join("tests"));
    let files = folders.filter_map(|folder| fs::read_dir(folder).ok());
    let paths = files.flatten().map(|file| file.unwrap().path());
    paths
        .filter(|path| path.extension().is_some_and(|is| is == end))
        .map(|path| path.with_extension(""))
        .collect()
}

/// The project of a test, with its parts from these folders.
fn project(at: &Path, ids: &[String], sha256: &str) -> Project {
    let text = fs::read_to_string(at.with_extension("json")).unwrap();
    let mut file: Value = serde_json::from_str(&text).unwrap();
    for part in file["parts"].as_array_mut().unwrap() {
        let kind = part["kind"].as_str().unwrap();
        assert!(ids.iter().any(|id| id == kind), "no part is called {kind}");
        part["kind"] = json!(format!("{THIS}:{kind}"));
    }
    file["format"] = json!(2);
    file["libraries"] = json!([{"from": THIS, "commit": "0".repeat(40), "sha256": sha256}]);
    Project::read(&file.to_string()).unwrap_or_else(|wrong| panic!("{wrong}"))
}

/// Tries the scenarios of one, and answers what went wrong.
fn tried(at: &Path, ids: &[String], sha256: &str) -> Result<(), String> {
    let project = project(at, ids, sha256);
    let hex = fs::read_to_string(at.with_extension("hex")).map_err(|e| e.to_string())?;
    let program = parse_hex(&hex).map_err(|e| e.to_string())?;
    let text = fs::read_to_string(at.with_extension("yaml")).map_err(|e| e.to_string())?;
    let scenarios = read(&text, "", &project, ENGLISH).map_err(|flaws| format!("{flaws:#?}"))?;
    for scenario in scenarios {
        let outcome = run(&project, &program, &Arc::new(scenario), ENGLISH, None);
        if !outcome.is_passed() {
            return Err(format!("{outcome:#?}"));
        }
    }
    Ok(())
}

#[test]
fn each_does_with_a_real_sketch_what_its_scenarios_say() {
    let packed = pack_folder(&root()).unwrap_or_else(|wrong| panic!("{wrong}"));
    let (sha256, library) = shelve(THIS, &packed).unwrap();
    let ids = library.parts.iter().map(|part| part.id.as_str());
    let ids: Vec<String> = ids
        .filter_map(|id| Some(id.split_once(':')?.1.to_owned()))
        .collect();
    let left = Mutex::new(tests("json"));
    let wrong = Mutex::new(Vec::new());
    let take = || {
        let mut left = left.lock().unwrap_or_else(PoisonError::into_inner);
        left.pop_first()
    };
    thread::scope(|scope| {
        for _ in 0..thread::available_parallelism().map_or(2, usize::from) {
            scope.spawn(|| {
                while let Some(at) = take() {
                    if let Err(why) = tried(&at, &ids, &sha256) {
                        let mut wrong = wrong.lock().unwrap_or_else(PoisonError::into_inner);
                        wrong.push(format!("{}: {why}", at.display()));
                    }
                }
            });
        }
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

#[test]
fn none_is_without_its_scenarios_its_sketch_or_its_program() {
    let projects = tests("json");
    for end in ["yaml", "ino", "hex"] {
        assert_eq!(tests(end), projects, "a .{end} for each .json");
    }
}
