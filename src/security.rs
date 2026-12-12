//! Admission to the desktop's secret entry fields.

#[cfg(target_os = "linux")]
#[path = "security/linux.rs"]
mod linux;

#[path = "security/memory.rs"]
pub(crate) mod memory;

use secret_protection_core::{Guarantee, Secret};

/// Confirms the guarantees required before the window handles a secret.
pub fn enter() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        linux::enter()
    }
    #[cfg(not(target_os = "linux"))]
    {
        Err(WINDOW_UNPROTECTED.into())
    }
}

/// Why the window takes no secret where Secret Protection Core 0.4.1 has no call that keeps the
/// window's own memory out of swap and dumps and other programs of the user out of it, short of
/// the isolation that would close its file dialogs, drops and clipboard. docs/ARCHITECTURE.md,
/// "Windows and macOS", lists each protection.
#[cfg(target_os = "macos")]
const WINDOW_UNPROTECTED: &str = "On macOS StegoCode cannot yet keep this window's memory out of \
     swap and core dumps, or keep other programs of your user from reading it. Secret entry \
     stays closed.";
#[cfg(windows)]
const WINDOW_UNPROTECTED: &str = "On Windows StegoCode cannot yet keep this window's memory out \
     of the page file and crash reports, or keep other programs of your user from reading it. \
     Secret entry stays closed.";
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
const WINDOW_UNPROTECTED: &str =
    "Secret entry requires a verified Linux desktop in this prototype.";

/// What the pages of a secret must have. Apple's systems keep no single page out of a dump; there
/// the process must write none (both core limits 0), which [`buffer`] and [`zeroed`] check, as
/// stego-core's strict mode does.
pub const GUARANTEES: &[Guarantee] = if cfg!(target_vendor = "apple") {
    &[Guarantee::Locked, Guarantee::OutOfChildren]
} else {
    &[
        Guarantee::Locked,
        Guarantee::OutOfDumps,
        Guarantee::OutOfChildren,
    ]
};

const UNPROTECTED_BUFFER: &str =
    "The secret buffer lacks required dump or child-process protection.";

/// Allocate secret storage and verify its page guarantees before any input is copied.
pub fn buffer(capacity: usize) -> Result<Secret, String> {
    let value = Secret::locked(capacity).map_err(|e| e.to_string())?;
    if !out_of_dumps(&value) || !value.is_out_of_children() {
        return Err(UNPROTECTED_BUFFER.into());
    }
    Ok(value)
}

/// `length` zero bytes with the guarantees of [`buffer`], for a file read in place.
pub fn zeroed(length: usize) -> Result<Secret, String> {
    let value = Secret::try_zeroed(length)
        .and_then(|bytes| bytes.require(GUARANTEES))
        .map_err(|e| e.to_string())?;
    if !out_of_dumps(&value) {
        return Err(UNPROTECTED_BUFFER.into());
    }
    Ok(value)
}

/// Whether a crash would leave the secret out of a dump: its pages on Linux and Windows, the
/// whole process on Apple's systems.
fn out_of_dumps(value: &Secret) -> bool {
    if cfg!(target_vendor = "apple") {
        secret_protection_core::core_dumps_off()
    } else {
        value.is_out_of_dumps()
    }
}
