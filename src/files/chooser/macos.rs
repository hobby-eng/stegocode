//! macOS file dialogs: NSOpenPanel and NSSavePanel. AppKit runs them on the main thread, so the
//! picker thread hands the panel to the window's event loop and waits for the person's answer.
//! The panel runs modeless, with a completion handler, so no second event loop runs inside it.
use super::{Choice, Kind};
use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSModalResponse, NSModalResponseOK, NSOpenPanel, NSSavePanel};
use objc2_foundation::{NSString, NSURL};
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};

type Answer = Result<Vec<String>, String>;

pub(super) fn show(choice: &Choice) -> Answer {
    let (sender, answer) = mpsc::channel();
    let choice = *choice;
    slint::invoke_from_event_loop(move || present(choice, sender))
        .map_err(|error| format!("File chooser unavailable: {error}"))?;
    // A panel dropped without an answer drops its sender too.
    answer
        .recv()
        .map_err(|_| "The file chooser could not complete.".to_owned())?
}

/// Opens the panel on the main thread; its handler sends the answer once the person closes it.
fn present(choice: Choice, sender: Sender<Answer>) {
    let Some(main) = MainThreadMarker::new() else {
        let _ = sender.send(Err("The file chooser must run on the main thread.".into()));
        return;
    };
    let message = NSString::from_str(choice.title);
    let start = pictures_dir().and_then(NSURL::from_file_path);
    if choice.kind == Kind::Save {
        let panel = NSSavePanel::savePanel(main);
        panel.setMessage(Some(&message));
        panel.setCanCreateDirectories(true);
        panel.setDirectoryURL(start.as_deref());
        if let Some(name) = choice.suggested {
            panel.setNameFieldStringValue(&NSString::from_str(name));
        }
        let shown = panel.clone();
        let handler = RcBlock::new(move |response: NSModalResponse| {
            let chosen = shown.URL().into_iter().collect();
            let _ = sender.send(answered(response, chosen));
        });
        panel.beginWithCompletionHandler(&handler);
        return;
    }
    let panel = NSOpenPanel::openPanel(main);
    panel.setMessage(Some(&message));
    panel.setCanChooseFiles(choice.kind != Kind::Folder);
    panel.setCanChooseDirectories(choice.kind == Kind::Folder);
    panel.setCanCreateDirectories(choice.kind == Kind::Folder);
    panel.setAllowsMultipleSelection(choice.kind == Kind::Photos);
    panel.setDirectoryURL(start.as_deref());
    let shown = panel.clone();
    let handler = RcBlock::new(move |response: NSModalResponse| {
        let _ = sender.send(answered(response, shown.URLs().to_vec()));
    });
    panel.beginWithCompletionHandler(&handler);
}

/// The chosen paths, or none when the person cancelled.
fn answered(response: NSModalResponse, chosen: Vec<Retained<NSURL>>) -> Answer {
    if response != NSModalResponseOK {
        return Ok(Vec::new());
    }
    chosen
        .iter()
        .map(|url| {
            url.to_file_path()
                .and_then(|path| path.into_os_string().into_string().ok())
                .ok_or_else(|| "Choose a file path that is valid Unicode.".to_owned())
        })
        .collect()
}

/// The person's Pictures folder, else the home folder.
fn pictures_dir() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let pictures = home.join("Pictures");
    Some(if pictures.is_dir() { pictures } else { home })
}
