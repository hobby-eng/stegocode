//! The repository's own tasks. `cargo xtask features` writes docs/FEATURES.md, the feature index
//! of docs/SETTINGS.md and the core coverage table of docs/ARCHITECTURE.md from src/features.rs;
//! `cargo xtask features --check` fails where a written file differs from it, or where a titled
//! control of the window (ui/) has no entry there.

#[path = "../../src/features.rs"]
mod features;
#[path = "write.rs"]
mod write;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let check = match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["features"] => false,
        ["features", "--check"] => true,
        _ => {
            eprintln!("usage: cargo xtask features [--check]");
            return ExitCode::from(2);
        }
    };
    let problems = match run(&root(), check) {
        Ok(problems) => problems,
        Err(error) => vec![error],
    };
    for problem in &problems {
        eprintln!("{problem}");
    }
    if problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The repository, one folder above this crate.
fn root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().unwrap_or(manifest).to_path_buf()
}

/// Writes or checks every generated file and checks the window's controls; the problems found.
fn run(root: &Path, check: bool) -> Result<Vec<String>, String> {
    let mut problems = write::untitled_controls(&root.join("ui"))?;
    let outputs = [
        ("docs/FEATURES.md", write::guide()),
        (
            "docs/SETTINGS.md",
            write::replaced(&read(root, "docs/SETTINGS.md")?, "index", &write::index())?,
        ),
        (
            "docs/ARCHITECTURE.md",
            write::replaced(
                &read(root, "docs/ARCHITECTURE.md")?,
                "core-coverage",
                &write::coverage(),
            )?,
        ),
    ];
    problems.extend(write::missing_guide_headings(&read(
        root,
        "docs/SETTINGS.md",
    )?));
    for (name, text) in outputs {
        let path = root.join(name);
        let current = std::fs::read_to_string(&path).unwrap_or_default();
        if current == text {
            continue;
        }
        if check {
            problems.push(format!(
                "{name} differs from src/features.rs: run cargo xtask features"
            ));
        } else {
            std::fs::write(&path, text).map_err(|error| format!("{name}: {error}"))?;
        }
    }
    Ok(problems)
}

fn read(root: &Path, name: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(name)).map_err(|error| format!("{name}: {error}"))
}
