//! Opens a local document or a web page with the system's own viewer: a fixed program and one
//! argument, never a shell. Each call waits for the system's answer, so call it off the event loop.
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

/// Opens a web address in the system's browser; true once the system took it.
pub(crate) fn open_link(url: &str) -> bool {
    #[cfg(unix)]
    {
        launch(url)
    }
    #[cfg(windows)]
    {
        system::open(std::ffi::OsStr::new(url))
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = url;
        false
    }
}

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
    if !path.is_absolute() {
        return None;
    }
    let bytes = std::os::unix::ffi::OsStrExt::as_bytes(path.as_os_str());
    Some(format!("file://{}", percent_encoded(bytes, b"/")))
}

/// `bytes` with every byte but letters, digits, `-._~` and those in `kept` percent-encoded.
pub(crate) fn percent_encoded(bytes: &[u8], kept: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut text = String::new();
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) || kept.contains(&byte) {
            text.push(char::from(byte));
        } else {
            let _ = write!(text, "%{byte:02X}");
        }
    }
    text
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
