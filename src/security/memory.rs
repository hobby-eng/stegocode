//! Locked-memory admission: an early check of the lock limit before a job, and on Linux an
//! explicit, process-local preparation of that limit in this executable.

#[cfg(target_os = "linux")]
#[path = "memory/linux.rs"]
mod linux;

const MIB: u64 = 1024 * 1024;

/// Room for the payload buffers beside the key stretch's memory.
const BUFFER_ROOM: u64 = 32 * MIB;

/// What a system without StegoCode's preparation tells the person instead.
#[cfg(target_os = "macos")]
const NO_PREPARATION: &str = "StegoCode cannot raise the limit on macOS: start it from a shell \
     whose locked-memory limit (ulimit -l) is higher.";
#[cfg(windows)]
const NO_PREPARATION: &str = "Windows sets no lock limit to prepare: each locked buffer grows \
     the working set it is locked in.";
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
const NO_PREPARATION: &str = "Memory preparation is available on Linux only.";

/// The locked memory a job with a key stretch of `memory_kib` needs at least.
fn needed(memory_kib: u32) -> u64 {
    u64::from(memory_kib) * 1024 + BUFFER_ROOM
}

/// Handle startup-only commands before workers or the GUI can start.
pub(crate) fn dispatch() -> Result<bool, String> {
    #[cfg(target_os = "linux")]
    {
        linux::dispatch()
    }
    #[cfg(not(target_os = "linux"))]
    {
        Ok(false)
    }
}

/// Open a new ordinary-user instance. Never transfers photos or secret state.
pub(crate) fn launch(mib: u64, ready: impl FnOnce()) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        linux::launch(mib, false, ready)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (mib, ready);
        Err(NO_PREPARATION.into())
    }
}

pub(crate) fn limits_text() -> String {
    #[cfg(target_os = "linux")]
    {
        linux::limits_text()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let room = match secret_protection_core::lockable_bytes() {
            Some(bytes) => format!("This window may lock {} MiB more. ", bytes / MIB),
            None => "No lock limit is set that StegoCode can read; SPC checks each locked buffer. "
                .to_owned(),
        };
        room + NO_PREPARATION
    }
}

/// Early lower-bound check. SPC still checks every allocation in the worker.
pub(crate) fn check_work(memory_kib: u32) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        linux::check_work(memory_kib)
    }
    // Where SPC reads no limit (Windows, or an unlimited macOS shell), each refused lock refuses
    // its job in the worker's strict mode.
    #[cfg(not(target_os = "linux"))]
    {
        let minimum = needed(memory_kib);
        match secret_protection_core::lockable_bytes() {
            Some(room) if room < minimum => Err(format!(
                "Locked-memory limit too low: this work factor needs at least {} MiB plus payload buffers. {NO_PREPARATION} SPC remains strict.",
                minimum.div_ceil(MIB)
            )),
            _ => Ok(()),
        }
    }
}

/// Startup intent only; this flag never bypasses the ordinary protection/worker checks.
pub(crate) const PREPARED_ARG: &str = "--prepared-stego";
const READY: &[u8] = b"STEGOCODE-PROTECTED-READY-v1\n";

pub(crate) fn notify_ready() -> Result<(), String> {
    use std::io::Write;
    let mut output = std::io::stdout().lock();
    output
        .write_all(READY)
        .and_then(|()| output.flush())
        .map_err(|e| e.to_string())
}

/// The handoff that only Linux's preparation starts.
#[cfg(any(target_os = "linux", test))]
fn wait_ready(input: &mut impl std::io::Read) -> Result<(), String> {
    let mut marker = [0_u8; READY.len()];
    input.read_exact(&mut marker).map_err(|_| {
        "The protected window could not start. This window is unchanged.".to_owned()
    })?;
    if marker != READY {
        return Err("The new window did not confirm protected startup.".into());
    }
    Ok(())
}

#[cfg(test)]
mod handoff_tests {
    #[test]
    fn readiness_requires_the_complete_marker() {
        assert!(super::wait_ready(&mut &super::READY[..]).is_ok());
        for input in [
            &b""[..],
            &super::READY[..super::READY.len() - 1],
            &b"STEGOCODE-PROTECTED-FAILED-v1\n"[..],
        ] {
            assert!(super::wait_ready(&mut &input[..]).is_err());
        }
    }
}
