//! Explicit clipboard copies of public text: the profile line and the self-test report. Only a
//! button the person presses reads or writes the clipboard; no secret goes through here.

/// The clipboard's text, for an explicit paste.
pub(super) fn read() -> Result<String, String> {
    // Slint 1.19 reaches the clipboard through its pinned context API.
    slint::private_unstable_api::ensure_context()
        .map_err(|error| error.to_string())
        .and_then(|context| {
            context
                .platform()
                .clipboard_text(slint::platform::Clipboard::DefaultClipboard)
                .ok_or_else(|| "No text is available from the clipboard.".to_owned())
        })
}

/// Puts public text on the clipboard, for an explicit copy.
pub(super) fn write(text: &str) -> Result<(), String> {
    let context = slint::private_unstable_api::ensure_context()
        .map_err(|error| format!("Cannot access the clipboard: {error}"))?;
    context
        .platform()
        .set_clipboard_text(text, slint::platform::Clipboard::DefaultClipboard);
    Ok(())
}
