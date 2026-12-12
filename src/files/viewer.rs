//! Opens a local document with the system's own viewer: a fixed program and one argument, never
//! a shell. Each call waits for the system's answer, so call it off the event loop.
use std::path::Path;

#[cfg(windows)]
#[path = "viewer/windows.rs"]
mod system;

/// The program that hands a file or a link to the desktop's viewer.
#[cfg(unix)]
const OPENER: &str = if cfg!(target_os = "macos") {
    "/usr/bin/open"
} else {
    "/usr/bin/xdg-open"
};

/// Opens the file at `path`, at `heading` where the viewer takes one; true once it opened.
pub(crate) fn open_document(path: &Path, heading: Option<&str>) -> bool {
    #[cfg(unix)]
    {
        let Some(plain) = file_url(path) else {
            return false;
        };
        let mut attempts = Vec::new();
        if let Some(heading) = heading {
            attempts.push(format!("{plain}#{heading}"));
        }
        attempts.push(plain);
        // A viewer that cannot take the heading still opens the file.
        attempts.into_iter().any(|argument| launch(&argument))
    }
    #[cfg(windows)]
    {
        // The shell opens a path by its type; a heading has no place in it.
        let _ = heading;
        system::open(path.as_os_str())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (path, heading);
        false
    }
}

#[cfg(unix)]
fn launch(argument: &str) -> bool {
    std::process::Command::new(OPENER)
        .arg(argument)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// A `file://` URL of an absolute path. Every byte but letters, digits, `-._~` and `/` is
/// percent-encoded, so a `#`, `?` or `%` in a folder name stays part of the path.
#[cfg(unix)]
fn file_url(path: &Path) -> Option<String> {
    use std::fmt::Write as _;
    if !path.is_absolute() {
        return None;
    }
    let bytes = std::os::unix::ffi::OsStrExt::as_bytes(path.as_os_str());
    let mut url = String::from("file://");
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            url.push(char::from(byte));
        } else {
            let _ = write!(url, "%{byte:02X}");
        }
    }
    Some(url)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn the_guide_url_keeps_every_byte_of_its_path() {
        assert_eq!(
            file_url(Path::new("/home/public/My Apps#1/100%/docs/SETTINGS.md")).as_deref(),
            Some("file:///home/public/My%20Apps%231/100%25/docs/SETTINGS.md")
        );
        assert_eq!(
            file_url(Path::new("/opt/\u{e9}t\u{e9}?/SETTINGS.md")).as_deref(),
            Some("file:///opt/%C3%A9t%C3%A9%3F/SETTINGS.md")
        );
        assert!(file_url(Path::new("docs/SETTINGS.md")).is_none());
    }
}
