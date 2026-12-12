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

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch copy of the generated places: the window, the guide and the architecture.
    fn scratch() -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |time| time.as_nanos());
        let root = std::env::temp_dir().join(format!("xtask-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(root.join("docs")).unwrap();
        std::fs::create_dir_all(root.join("ui")).unwrap();
        std::fs::write(
            root.join("ui/app.slint"),
            "Action { text: \"Add files…\"; }",
        )
        .unwrap();
        let headings: String = features::FEATURES
            .iter()
            .filter(|feature| !feature.guide.is_empty())
            .map(|feature| format!("## {}\n", feature.guide))
            .collect();
        let settings = format!("<!-- features:index -->\n<!-- /features:index -->\n{headings}");
        std::fs::write(root.join("docs/SETTINGS.md"), settings).unwrap();
        std::fs::write(
            root.join("docs/ARCHITECTURE.md"),
            "<!-- features:core-coverage -->\n<!-- /features:core-coverage -->\n",
        )
        .unwrap();
        std::fs::write(root.join("docs/FEATURES.md"), "edited by hand\n").unwrap();
        root
    }

    #[test]
    fn the_check_fails_on_drift_and_writes_nothing() {
        let root = scratch();
        let problems = run(&root, true).unwrap();
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems.iter().all(|problem| problem.contains("differs")));
        let kept = std::fs::read_to_string(root.join("docs/FEATURES.md")).unwrap();
        assert_eq!(kept, "edited by hand\n");
        assert!(run(&root, false).unwrap().is_empty());
        assert!(run(&root, true).unwrap().is_empty());
        std::fs::write(
            root.join("ui/app.slint"),
            "Action { text: \"Not a function\"; }",
        )
        .unwrap();
        assert_eq!(run(&root, true).unwrap().len(), 1);
        std::fs::remove_dir_all(root).unwrap();
    }
}
