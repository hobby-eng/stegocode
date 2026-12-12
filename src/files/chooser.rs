//! File choices. Each role asks for one kind of choice, the same on every system; the system's
//! own dialog asks it. Output kind is explicit: JPEG, photo set, or recovered bytes.
use std::path::Path;

#[cfg(target_os = "linux")]
#[path = "chooser/zenity.rs"]
mod system;

#[cfg(windows)]
#[path = "chooser/windows.rs"]
mod system;

#[cfg(target_os = "macos")]
#[path = "chooser/macos.rs"]
mod system;

/// What a dialog asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Several existing files: the carrier photos.
    Photos,
    /// One existing file.
    File,
    /// One existing folder, for a recovered file.
    Folder,
    /// A new name to save under.
    Save,
}

/// One dialog: its kind, its title, the name a save suggests and whether the result is a JPEG.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Choice {
    kind: Kind,
    title: &'static str,
    suggested: Option<&'static str>,
    jpeg: bool,
}

impl Choice {
    /// The dialog a role asks for in an operation; recovery (3 and 4) saves into a folder.
    fn of(role: i32, operation: i32) -> Result<Self, String> {
        let plain = |kind, title| Self {
            kind,
            title,
            suggested: None,
            jpeg: false,
        };
        Ok(match role {
            0 => plain(Kind::Photos, "Choose photos"),
            1 => plain(Kind::File, "Choose the additional JPEG"),
            2 | 3 => plain(Kind::File, "Choose a payload file"),
            4 | 8 if matches!(operation, 3 | 4) => plain(Kind::Folder, "Choose recovery folder"),
            4 | 8 => Self {
                kind: Kind::Save,
                title: if operation == 2 {
                    "Name a new output folder"
                } else {
                    "Save a new file"
                },
                suggested: Some(suggested_name(operation)),
                jpeg: operation == 1,
            },
            _ => return Err("Unknown file choice.".into()),
        })
    }
}

pub(super) fn choose(role: i32, operation: i32) -> Result<Vec<String>, String> {
    let choice = Choice::of(role, operation)?;
    let chosen = show(&choice)?;
    if choice.jpeg {
        chosen.iter().map(|path| jpeg_path(path)).collect()
    } else {
        Ok(chosen)
    }
}

/// The system's dialog; an empty list when the person cancels it.
#[cfg(any(target_os = "linux", windows, target_os = "macos"))]
fn show(choice: &Choice) -> Result<Vec<String>, String> {
    system::show(choice)
}

#[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
fn show(_choice: &Choice) -> Result<Vec<String>, String> {
    Err("File dialogs are not available on this system.".into())
}

fn suggested_name(operation: i32) -> &'static str {
    match operation {
        1 => "out.jpg",
        2 => "out",
        _ => "recovered.bin",
    }
}

fn jpeg_path(value: &str) -> Result<String, String> {
    let path = Path::new(value);
    match path.extension().and_then(|ext| ext.to_str()) {
        None | Some("") => Ok(path.with_extension("jpg").to_string_lossy().into_owned()),
        Some(ext) if ext.eq_ignore_ascii_case("jpg") || ext.eq_ignore_ascii_case("jpeg") => {
            Ok(value.to_owned())
        }
        Some(_) => Err("The result is a JPEG. Choose a .jpg or .jpeg filename.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jpeg_extension_is_added_only_when_missing() {
        assert_eq!(jpeg_path("/public/out"), Ok("/public/out.jpg".into()));
        assert_eq!(jpeg_path("/public/out."), Ok("/public/out.jpg".into()));
        assert_eq!(jpeg_path("/public/out.JPEG"), Ok("/public/out.JPEG".into()));
        assert!(jpeg_path("/public/out.png").is_err());
        assert_eq!(suggested_name(1), "out.jpg");
        assert_eq!(suggested_name(2), "out");
        assert_eq!(suggested_name(3), "recovered.bin");
    }

    #[test]
    fn each_role_asks_for_its_own_kind_of_choice() {
        let kind = |role, operation| Choice::of(role, operation).map(|choice| choice.kind);
        assert_eq!(kind(0, 0), Ok(Kind::Photos));
        assert_eq!(kind(1, 5), Ok(Kind::File));
        assert_eq!(kind(2, 2), Ok(Kind::File));
        assert_eq!(kind(3, 2), Ok(Kind::File));
        for role in [4, 8] {
            assert_eq!(kind(role, 3), Ok(Kind::Folder));
            assert_eq!(kind(role, 4), Ok(Kind::Folder));
            assert_eq!(kind(role, 1), Ok(Kind::Save));
            assert_eq!(kind(role, 2), Ok(Kind::Save));
        }
        let single = Choice::of(4, 1);
        assert!(single.is_ok_and(|choice| choice.jpeg && choice.suggested == Some("out.jpg")));
        let set = Choice::of(8, 2);
        assert!(set.is_ok_and(|choice| !choice.jpeg && choice.title == "Name a new output folder"));
        assert!(Choice::of(5, 1).is_err());
    }
}
