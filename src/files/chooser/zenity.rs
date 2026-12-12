//! Linux file dialogs through Zenity, in its own process with no secret arguments.
use super::{Choice, Kind};
use std::path::PathBuf;

pub(super) fn show(choice: &Choice) -> Result<Vec<String>, String> {
    let mut command = std::process::Command::new("/usr/bin/zenity");
    command.arg("--file-selection");
    let title = format!("--title={}", choice.title);
    match choice.kind {
        Kind::Photos => {
            command.args([title.as_str(), "--multiple", "--separator=\u{1f}"]);
        }
        Kind::File => {
            command.arg(title);
        }
        Kind::Folder => {
            command.args(["--directory", title.as_str()]);
        }
        Kind::Save => {
            command.args(["--save", title.as_str()]);
        }
    }
    let save_name = choice.suggested.filter(|_| choice.kind == Kind::Save);
    if let Some(directory) = pictures_dir() {
        let initial = match save_name {
            Some(name) => directory.join(name),
            None => directory.join(""),
        };
        let mut argument = std::ffi::OsString::from("--filename=");
        argument.push(initial);
        if save_name.is_none() {
            argument.push(std::path::MAIN_SEPARATOR.to_string());
        }
        command.arg(argument);
    } else if let Some(name) = save_name {
        command.arg(format!("--filename={name}"));
    }
    if choice.jpeg {
        command.arg("--file-filter=JPEG image | *.jpg *.jpeg *.JPG *.JPEG");
    }
    let result = command
        .output()
        .map_err(|e| format!("File chooser unavailable: {e}"))?;
    if result.status.code() == Some(1) {
        return Ok(Vec::new());
    }
    if !result.status.success() {
        return Err("The file chooser could not complete.".into());
    }
    let chosen = String::from_utf8(result.stdout).map_err(|_| "Choose a UTF-8 file path.")?;
    Ok(chosen
        .trim_end_matches('\n')
        .split('\u{1f}')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect())
}

fn pictures_dir() -> Option<PathBuf> {
    // XDG resolves localized and relocated Pictures directories without evaluating shell files.
    if let Ok(result) = std::process::Command::new("/usr/bin/xdg-user-dir")
        .arg("PICTURES")
        .output()
        && result.status.success()
        && let Ok(text) = String::from_utf8(result.stdout)
    {
        let path = PathBuf::from(text.trim_end_matches('\n'));
        if path.is_absolute() && path.is_dir() {
            return Some(path);
        }
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let pictures = home.join("Pictures");
    Some(if pictures.is_dir() { pictures } else { home })
}
