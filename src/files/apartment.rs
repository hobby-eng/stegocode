//! A COM apartment for the shell calls of one thread: the file dialogs and ShellExecuteW.
#![allow(unsafe_code, reason = "COM initialization is a foreign call")]

use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
};

/// COM on the calling thread from `enter` until the drop; the pointer keeps it on that thread.
pub(super) struct Apartment(std::marker::PhantomData<*const ()>);

impl Apartment {
    /// Enters a single-threaded apartment, as the shell's dialogs and extensions expect.
    pub(super) fn enter() -> Result<Self, String> {
        // SAFETY: no reserved pointer; the thread is a helper of its own that runs no other COM.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }
            .ok()
            .map_err(|error| format!("The Windows shell is unavailable: {}", error.message()))?;
        Ok(Self(std::marker::PhantomData))
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: balances the successful CoInitializeEx of `enter` on the same thread, as the
        // value is neither Send nor Sync.
        unsafe { CoUninitialize() };
    }
}
