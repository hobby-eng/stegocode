//! Standalone StegoCode uses the same window and protected workers as an embedded workspace.
use std::error::Error;

#[global_allocator]
static ALLOCATOR: secret_protection_core::ZeroingAllocator =
    secret_protection_core::ZeroingAllocator;

fn main() -> Result<(), Box<dyn Error>> {
    if let Some(desktop) = stegocode::Desktop::start()? {
        desktop.run()?;
    }
    Ok(())
}
