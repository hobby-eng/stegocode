//! Admission to the desktop's secret entry fields.

#[cfg(target_os = "linux")]
#[path = "security/linux.rs"]
mod linux;

#[path = "security/memory.rs"]
pub(crate) mod memory;

use secret_protection_core::{Guarantee, Secret};
use std::sync::atomic::{AtomicBool, Ordering};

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

/// Whether this process requires a secret's pages to be locked: yes, until the person chooses to go
/// on without for this window, or a worker's request carries that choice. No file keeps it.
static LOCK_REQUIRED: AtomicBool = AtomicBool::new(true);

/// Bytes of the protected stack that strict work runs on.
const STACK_BYTES: usize = 1024 * 1024;

const UNPROTECTED_BUFFER: &str =
    "The secret buffer lacks required dump or child-process protection.";

/// Whether secrets must lie in locked pages in this process.
pub fn lock_required() -> bool {
    LOCK_REQUIRED.load(Ordering::Relaxed)
}

/// From now until the window closes (`require_lock`), a secret's pages need every guarantee but
/// the lock; in a worker, for its one job.
pub fn go_on_without_lock() {
    LOCK_REQUIRED.store(false, Ordering::Relaxed);
}

/// Locked memory is required again: each new window starts so, also inside a host such as Medley,
/// which opens the window again in the same process.
pub fn require_lock() {
    LOCK_REQUIRED.store(true, Ordering::Relaxed);
}

/// The early check of the lock limit before work with a key stretch of `memory_kib`; none once
/// the person chose to go on without locked memory. The worker still checks free memory.
pub(crate) fn check_locked_memory(memory_kib: u32) -> Result<(), String> {
    if !lock_required() {
        return Ok(());
    }
    memory::check_work(memory_kib)
}

/// What the pages of a secret must have, with the lock or without it. Apple's systems keep no
/// single page out of a dump; there the process must write none (both core limits 0), which
/// [`buffer`], [`zeroed`] and [`strict`] check, as stego-core's strict mode does.
pub fn guarantees(locked: bool) -> &'static [Guarantee] {
    use Guarantee::{Locked, OutOfChildren, OutOfDumps};
    match (locked, cfg!(target_vendor = "apple")) {
        (true, false) => &[Locked, OutOfDumps, OutOfChildren],
        (true, true) => &[Locked, OutOfChildren],
        (false, false) => &[OutOfDumps, OutOfChildren],
        (false, true) => &[OutOfChildren],
    }
}

/// Allocate secret storage and verify its page guarantees before any input is copied. Without
/// the lock, SPC still locks what the limit allows.
pub fn buffer(capacity: usize) -> Result<Secret, String> {
    let value = if lock_required() {
        Secret::locked(capacity)
    } else {
        Secret::try_with_capacity(capacity)
    }
    .map_err(|e| e.to_string())?;
    if !out_of_dumps(&value) || !value.is_out_of_children() {
        return Err(UNPROTECTED_BUFFER.into());
    }
    Ok(value)
}

/// `length` zero bytes with the guarantees of [`buffer`], for a file read in place.
pub fn zeroed(length: usize) -> Result<Secret, String> {
    let value = Secret::try_zeroed(length)
        .and_then(|bytes| bytes.require(guarantees(lock_required())))
        .map_err(|e| e.to_string())?;
    if !out_of_dumps(&value) {
        return Err(UNPROTECTED_BUFFER.into());
    }
    Ok(value)
}

/// Runs `work` as SPC's strict work: on a protected stack, where every buffer SPC makes meanwhile
/// on this thread, stego-core's jobs included, must have the page guarantees in force.
pub fn strict<R: Send>(work: impl FnOnce() -> R + Send) -> Result<R, String> {
    if cfg!(target_vendor = "apple") && !secret_protection_core::core_dumps_off() {
        return Err(UNPROTECTED_BUFFER.into());
    }
    secret_protection_core::strict(guarantees(lock_required()), STACK_BYTES, work)
        .map_err(|e| e.to_string())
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

#[cfg(test)]
mod tests {
    use super::*;

    /// SPC's strict work without the lock still requires every other guarantee, also in the
    /// strict work nested in it, as stego-core's jobs run. Going without the lock is
    /// process-wide, so the check runs in a child of the test binary.
    #[test]
    fn strict_work_without_the_lock_keeps_every_other_guarantee() -> Result<(), String> {
        const CHILD: &str = "STEGOCODE_STRICT_WITHOUT_LOCK";
        const NAME: &str =
            "security::tests::strict_work_without_the_lock_keeps_every_other_guarantee";
        if std::env::var_os(CHILD).is_none() {
            let program = std::env::current_exe().map_err(|e| e.to_string())?;
            let status = std::process::Command::new(program)
                .args(["--exact", NAME, "--test-threads=1"])
                .env(CHILD, "1")
                .status()
                .map_err(|e| e.to_string())?;
            assert!(status.success());
            return Ok(());
        }
        let required = || {
            let nested = secret_protection_core::strict(&[], 1 << 16, || {
                secret_protection_core::strict_required()
            });
            (secret_protection_core::strict_required(), nested.ok())
        };
        assert_eq!(strict(required)?.0, guarantees(true));
        go_on_without_lock();
        let (own, nested) = strict(required)?;
        assert_eq!(own, guarantees(false));
        assert_eq!(nested.as_deref(), Some(guarantees(false)));
        assert!(buffer(64).is_ok_and(|secret| secret.is_out_of_children()));
        require_lock();
        assert!(lock_required());
        Ok(())
    }

    #[test]
    fn locked_memory_is_required_unless_the_person_chose_otherwise() {
        // No test of this process makes the choice; one that does runs in a child process.
        assert!(lock_required());
        assert!(guarantees(true).contains(&Guarantee::Locked));
        assert!(!guarantees(false).contains(&Guarantee::Locked));
        // Going on without the lock keeps every other guarantee.
        for guarantee in guarantees(true) {
            assert!(*guarantee == Guarantee::Locked || guarantees(false).contains(guarantee));
        }
    }
}
