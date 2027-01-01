//! Writes `protobench.library`, or checks that it is what the folder packs to.

use std::{env, fs, path::Path, process::ExitCode};

use protobench_library::{FILE, Library, pack_folder};

fn run(does: &str, folder: &Path) -> Result<String, String> {
    let packed = pack_folder(folder)?;
    // The code of each has to start as well.
    let library: &'static Library = Box::leak(Box::new(Library::read(&packed)?));
    for part in &library.parts {
        if let Some(code) = &part.code {
            let runs = protobench_parts::code::check(&part.id, code);
            runs.map_err(|wrong| format!("the part `{}`: {wrong}", part.id))?;
        }
    }
    let (file, size) = (folder.join(FILE), packed.len().div_ceil(1024));
    if does == "check" {
        let there = fs::read(&file).map_err(|wrong| format!("{FILE}: {wrong}"))?;
        if there != packed {
            return Err(format!(
                "{FILE} is not what the folders pack to: run ./pack.sh"
            ));
        }
        return Ok(format!("{FILE} is what the folders pack to: {size} KB"));
    }
    fs::write(&file, packed).map_err(|wrong| format!("{FILE}: {wrong}"))?;
    Ok(format!("{FILE}: {} parts, {size} KB", library.parts.len()))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let [does, folder] =
        [("pack", 0), (".", 1)].map(|(usual, n)| args.get(n).map_or(usual, String::as_str));
    match run(does, Path::new(folder)) {
        Ok(said) => {
            println!("{said}");
            ExitCode::SUCCESS
        }
        Err(wrong) => {
            eprintln!("{wrong}");
            ExitCode::FAILURE
        }
    }
}
