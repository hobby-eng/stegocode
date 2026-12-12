//! Windows file dialogs: the shell's IFileOpenDialog and IFileSaveDialog, on the picker thread.
#![allow(unsafe_code, reason = "the shell's dialogs are COM interfaces")]

use super::super::apartment::Apartment;
use super::{Choice, Kind};
use windows::Win32::Foundation::ERROR_CANCELLED;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FILEOPENDIALOGOPTIONS, FOLDERID_Pictures, FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST,
    FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, FileOpenDialog,
    FileSaveDialog, IFileDialog, IFileOpenDialog, IFileSaveDialog, IShellItem, KF_FLAG_DEFAULT,
    SHGetKnownFolderItem, SIGDN_FILESYSPATH,
};
use windows::core::{HRESULT, HSTRING, w};

pub(super) fn show(choice: &Choice) -> Result<Vec<String>, String> {
    let _apartment = Apartment::enter()?;
    let shown = match choice.kind {
        Kind::Save => save(choice),
        Kind::Photos | Kind::File | Kind::Folder => open(choice),
    };
    match shown {
        Ok(paths) => paths.iter().map(path_text).collect(),
        // Closing the dialog without a choice is an answer, not a failure.
        Err(error) if error.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => Ok(Vec::new()),
        Err(error) => Err(format!(
            "The file chooser could not complete: {}",
            error.message()
        )),
    }
}

fn open(choice: &Choice) -> windows::core::Result<Vec<IShellItem>> {
    // SAFETY: creates the shell's own dialog object in this thread's apartment.
    let dialog: IFileOpenDialog =
        unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)? };
    let options = match choice.kind {
        Kind::Photos => FOS_ALLOWMULTISELECT | FOS_FILEMUSTEXIST,
        Kind::Folder => FOS_PICKFOLDERS,
        Kind::File | Kind::Save => FOS_FILEMUSTEXIST,
    };
    prepare(&dialog, choice, options, FILEOPENDIALOGOPTIONS(0))?;
    // SAFETY: the dialog lives for these calls; no owner window, as the window runs on another
    // thread. Each item of the results is a new reference that the vector owns.
    unsafe {
        dialog.Show(None)?;
        let items = dialog.GetResults()?;
        (0..items.GetCount()?)
            .map(|index| items.GetItemAt(index))
            .collect()
    }
}

fn save(choice: &Choice) -> windows::core::Result<Vec<IShellItem>> {
    // SAFETY: creates the shell's own dialog object in this thread's apartment.
    let dialog: IFileSaveDialog =
        unsafe { CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)? };
    // A save never replaces a file, so the dialog does not offer to.
    prepare(
        &dialog,
        choice,
        FILEOPENDIALOGOPTIONS(0),
        FOS_OVERWRITEPROMPT,
    )?;
    // SAFETY: the dialog and the static strings live for these calls.
    unsafe {
        if let Some(name) = choice.suggested {
            dialog.SetFileName(&HSTRING::from(name))?;
        }
        if choice.jpeg {
            let jpeg = COMDLG_FILTERSPEC {
                pszName: w!("JPEG image"),
                pszSpec: w!("*.jpg;*.jpeg"),
            };
            dialog.SetFileTypes(&[jpeg])?;
            dialog.SetDefaultExtension(w!("jpg"))?;
        }
        dialog.Show(None)?;
        Ok(vec![dialog.GetResult()?])
    }
}

/// The title, the options every choice shares and the Pictures folder to start in.
fn prepare(
    dialog: &IFileDialog,
    choice: &Choice,
    add: FILEOPENDIALOGOPTIONS,
    remove: FILEOPENDIALOGOPTIONS,
) -> windows::core::Result<()> {
    // SAFETY: the dialog and the title's string live for these calls.
    unsafe {
        dialog.SetTitle(&HSTRING::from(choice.title))?;
        let options = dialog.GetOptions()? | add | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST;
        dialog.SetOptions(options & !remove)?;
        // The dialog still opens where the person last was; Pictures is its first place.
        if let Ok(pictures) =
            SHGetKnownFolderItem::<IShellItem>(&FOLDERID_Pictures, KF_FLAG_DEFAULT, None)
        {
            dialog.SetDefaultFolder(&pictures)?;
        }
    }
    Ok(())
}

/// The file system path of a chosen item.
fn path_text(item: &IShellItem) -> Result<String, String> {
    // SAFETY: the item lives for the call; the name it returns is freed once, after the copy.
    unsafe {
        let name = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|error| error.message())?;
        let text = name.to_string();
        CoTaskMemFree(Some(name.0.cast_const().cast()));
        text.map_err(|_| "Choose a file path that is valid Unicode.".to_owned())
    }
}
