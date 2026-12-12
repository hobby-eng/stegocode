//! What `cargo xtask features` writes and checks, all from `crate::features`.

use crate::features::{CORE_NOT_CALLED, FEATURES, Feature, Group, Host, View};
use std::fmt::Write as _;
use std::path::Path;

/// The controls whose literal title must name a function, as the window's .slint files write
/// them: `MenuButton { text: "…"` and the like.
const TITLED: [&str; 5] = ["MenuButton", "Action", "CheckBox", "HelpLabel", "Heading"];

/// Titles that name no function of their own: the menu bar's names, whose items each have one,
/// and the window's frame buttons and every dialog's Close.
const UNNAMED: [&str; 8] = ["File", "View", "Tools", "Help", "×", "−", "□", "Close"];

/// The note at the top of every block this task writes.
const WRITTEN: &str =
    "<!-- Written by `cargo xtask features` from src/features.rs; edit that file, not this. -->";

/// docs/FEATURES.md: every function by part, with where it is, its keys and what it does.
pub(crate) fn guide() -> String {
    let mut text = format!(
        "# Features\n\n{WRITTEN}\n\nEvery function of StegoCode: where it is, its keys, the view \
         it shows in, the systems it works on, and what it does. The \
         [settings guide](SETTINGS.md) explains each setting in depth.\n\n"
    );
    for group in Group::ALL {
        let _ = writeln!(
            text,
            "- [{}](#{})",
            group.heading(),
            anchor(group.heading())
        );
    }
    for group in Group::ALL {
        let _ = write!(text, "\n## {}\n", group.heading());
        for feature in FEATURES.iter().filter(|feature| feature.group == group) {
            let _ = write!(
                text,
                "\n### {}\n\n{}\n\n{}\n",
                feature.title,
                facts(feature),
                feature.about
            );
            if !feature.labels.is_empty() {
                let _ = write!(text, "\nAlso shown as: {}.\n", feature.labels.join(", "));
            }
            if !feature.core.is_empty() {
                let items: Vec<String> = feature
                    .core
                    .iter()
                    .map(|item| format!("`{item}`"))
                    .collect();
                let _ = write!(text, "\nCore: {}.\n", items.join(", "));
            }
        }
    }
    text
}

/// A function's line of facts: where, keys, view, systems and window.
fn facts(feature: &Feature) -> String {
    let mut facts = vec![feature.place.to_owned()];
    if let Some((keys, _)) = feature.keys {
        facts.push(format!("keys {keys}"));
    }
    facts.push(
        match feature.view {
            View::Both => "Simple and Advanced",
            View::Advanced => "Advanced",
        }
        .to_owned(),
    );
    facts.push(feature.systems.text().to_owned());
    match feature.host {
        Host::Both => {}
        Host::Standalone => facts.push("the standalone window".to_owned()),
        Host::Hosted => facts.push("inside Medley".to_owned()),
    }
    if !feature.guide.is_empty() {
        facts.push(format!(
            "guide: [{}](SETTINGS.md#{})",
            feature.guide,
            anchor(feature.guide)
        ));
    }
    facts.join(" · ")
}

/// The index at the top of docs/SETTINGS.md: each setting's section and where it is.
pub(crate) fn index() -> String {
    let mut text = format!("{WRITTEN}\n\n");
    for feature in FEATURES.iter().filter(|feature| !feature.guide.is_empty()) {
        let _ = writeln!(
            text,
            "- [{}](#{}): {}, in {}.",
            feature.guide,
            anchor(feature.guide),
            feature.title,
            feature.place
        );
    }
    text
}

/// The core coverage table of docs/ARCHITECTURE.md: each function's core items, then the items
/// the window does not call.
pub(crate) fn coverage() -> String {
    let mut rows = vec![(
        "Core items".to_owned(),
        "Where the window covers them".to_owned(),
    )];
    for feature in FEATURES.iter().filter(|feature| !feature.core.is_empty()) {
        let items: Vec<String> = feature
            .core
            .iter()
            .map(|item| format!("`{item}`"))
            .collect();
        rows.push((
            items.join(", "),
            format!("{} ({})", feature.title, feature.place),
        ));
    }
    for (item, note) in CORE_NOT_CALLED {
        rows.push((format!("`{item}`"), (*note).to_owned()));
    }
    let width = |pick: fn(&(String, String)) -> &String| {
        rows.iter()
            .map(|row| pick(row).chars().count())
            .max()
            .unwrap_or(0)
    };
    let (left, right) = (width(|row| &row.0), width(|row| &row.1));
    let mut text = format!("{WRITTEN}\n\n");
    for (index, (first, second)) in rows.iter().enumerate() {
        let _ = writeln!(text, "| {} | {} |", pad(first, left), pad(second, right));
        if index == 0 {
            let _ = writeln!(text, "| {} | {} |", "-".repeat(left), "-".repeat(right));
        }
    }
    text
}

fn pad(text: &str, width: usize) -> String {
    format!(
        "{text}{}",
        " ".repeat(width.saturating_sub(text.chars().count()))
    )
}

/// `text` with the block between `<!-- features:NAME -->` and `<!-- /features:NAME -->` replaced.
pub(crate) fn replaced(text: &str, name: &str, block: &str) -> Result<String, String> {
    let (start, end) = (
        format!("<!-- features:{name} -->\n"),
        format!("<!-- /features:{name} -->"),
    );
    let from = text
        .find(&start)
        .map(|at| at + start.len())
        .ok_or_else(|| format!("the marker {start:?} is missing"))?;
    let to = text[from..]
        .find(&end)
        .map(|at| at + from)
        .ok_or_else(|| format!("the marker {end:?} is missing"))?;
    // dprint keeps a blank line before the closing marker.
    Ok(format!("{}{block}\n{}", &text[..from], &text[to..]))
}

/// Each function's guide heading that docs/SETTINGS.md lacks.
pub(crate) fn missing_guide_headings(settings: &str) -> Vec<String> {
    FEATURES
        .iter()
        .filter(|feature| {
            !feature.guide.is_empty()
                && !settings
                    .lines()
                    .any(|line| line == format!("## {}", feature.guide))
        })
        .map(|feature| {
            format!(
                "docs/SETTINGS.md has no section {:?} for {}",
                feature.guide, feature.id
            )
        })
        .collect()
}

/// Every titled control of the window without a function of that title or label, and every menu
/// shortcut that differs from its function's keys.
pub(crate) fn untitled_controls(folder: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let mut files = Vec::new();
    collect(folder, &mut files)?;
    for file in files {
        let text = std::fs::read_to_string(&file)
            .map_err(|error| format!("{}: {error}", file.display()))?;
        for (kind, title, shortcut) in controls(&text) {
            if UNNAMED.contains(&title.as_str()) {
                continue;
            }
            let named = FEATURES
                .iter()
                .find(|feature| feature.title == title || feature.labels.contains(&title.as_str()));
            match named {
                None => problems.push(format!(
                    "{}: {kind} {title:?} has no entry in src/features.rs",
                    file.display()
                )),
                Some(feature) => {
                    if let Some(keys) = shortcut
                        && feature.keys.map(|(own, _)| own) != Some(keys.as_str())
                    {
                        problems.push(format!(
                            "{}: {title:?} shows {keys}, src/features.rs says {:?}",
                            file.display(),
                            feature.keys
                        ));
                    }
                }
            }
        }
    }
    Ok(problems)
}

/// The .slint files beneath `folder`.
fn collect(folder: &Path, files: &mut Vec<std::path::PathBuf>) -> Result<(), String> {
    let entries =
        std::fs::read_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.is_dir() {
            collect(&path, files)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "slint")
        {
            files.push(path);
        }
    }
    files.sort();
    Ok(())
}

/// Each titled control's kind, literal title and literal shortcut: the properties written in the
/// control's own braces, outside the blocks nested in them.
fn controls(text: &str) -> Vec<(&'static str, String, Option<String>)> {
    let mut found = Vec::new();
    for kind in TITLED {
        let opening = format!("{kind} {{");
        let mut rest = text;
        while let Some(at) = rest.find(&opening) {
            let body = &rest[at + opening.len()..];
            // A word that only ends in the kind's name, such as `SomeAction {`, is another type.
            let whole = rest[..at]
                .chars()
                .last()
                .is_none_or(|before| !before.is_alphanumeric() && before != '-');
            let own = own_properties(body);
            if whole && let Some(title) = literal(&own, "text: \"") {
                found.push((kind, title, literal(&own, "shortcut: \"")));
            }
            rest = body;
        }
    }
    found
}

/// The text of a control's body at its own level, up to its closing brace.
fn own_properties(body: &str) -> String {
    let mut depth = 0_usize;
    let mut own = String::new();
    for character in body.chars() {
        match character {
            '{' => depth += 1,
            '}' if depth == 0 => break,
            '}' => depth -= 1,
            _ if depth == 0 => own.push(character),
            _ => {}
        }
    }
    own
}

/// The string after `key` up to its closing quote.
fn literal(text: &str, key: &str) -> Option<String> {
    let start = text.find(key)? + key.len();
    let end = text[start..].find('"')?;
    Some(text[start..start + end].to_owned())
}

/// A heading's anchor as Markdown viewers make it: lower case, words joined by hyphens.
fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_control_is_read_at_its_own_level_with_its_shortcut() {
        let text = "MenuButton { text: \"Add files…\"; shortcut: \"Ctrl+O\"; clicked => { a(); } }\n\
                    Action { focused => { b(); } text: \"Clear session\"; }\n\
                    SomeAction { text: \"Not a control\"; }\n\
                    Heading { text: root.title; }";
        let found = controls(text);
        assert!(found.contains(&("MenuButton", "Add files…".into(), Some("Ctrl+O".into()))));
        assert!(found.contains(&("Action", "Clear session".into(), None)));
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn every_titled_control_of_the_window_has_an_entry() {
        let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui");
        assert_eq!(untitled_controls(&ui), Ok(Vec::new()));
        let mut files = Vec::new();
        collect(&ui, &mut files).unwrap();
        let count: usize = files
            .iter()
            .map(|file| controls(&std::fs::read_to_string(file).unwrap()).len())
            .sum();
        // The window has far more titled controls than this; a reader that found few broke.
        assert!(count > 50, "{count}");
    }

    #[test]
    fn a_block_is_replaced_between_its_markers_only() {
        let text = "a\n<!-- features:x -->\nold\n<!-- /features:x -->\nb";
        assert_eq!(
            replaced(text, "x", "new\n").unwrap(),
            "a\n<!-- features:x -->\nnew\n\n<!-- /features:x -->\nb"
        );
        assert!(replaced(text, "y", "new\n").is_err());
    }
}
