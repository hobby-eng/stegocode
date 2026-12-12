//! StegoCode desktop integration. The host installs the SPC zeroing allocator and calls
//! Desktop::start before starting a toolkit, thread or file reader. Worker entry and the
//! memory-preparation handoff always use the executable that started this process.

mod features;
mod files;
mod jobs;
mod security;
mod workspaces;

use std::{error::Error, path::PathBuf};
pub use workspaces::stegocode::Workspace;

/// Startup result kept by the viewer. No passwords, carriers or private session live here.
pub struct Desktop {
    protection: Result<(), String>,
    paths: Vec<PathBuf>,
    prepared: bool,
}

impl Desktop {
    /// Dispatch helper roles or initialize process protection and Slint exactly once.
    /// A helper process must exit when this returns None.
    pub fn start() -> Result<Option<Self>, Box<dyn Error>> {
        if security::memory::dispatch()? || jobs::serve_if_worker()? {
            return Ok(None);
        }
        let arguments: Vec<_> = std::env::args_os().skip(1).collect();
        let prepared = arguments
            .first()
            .is_some_and(|arg| arg == security::memory::PREPARED_ARG);
        if prepared && arguments.len() != 1 {
            return Err("Invalid prepared startup arguments".into());
        }
        let protection = security::enter();
        let paths = if prepared {
            Vec::new()
        } else {
            arguments.into_iter().map(PathBuf::from).collect()
        };
        slint::BackendSelector::new()
            .backend_name("winit".into())
            .renderer_name("software".into())
            .select()?;
        Ok(Some(Self {
            protection,
            paths,
            prepared,
        }))
    }

    /// A prepared host must open the workspace immediately, before showing its viewer.
    pub fn prepared(&self) -> bool {
        self.prepared
    }

    /// Take public command-line paths for the viewer. They never become private carriers.
    pub fn take_paths(&mut self) -> Vec<PathBuf> {
        std::mem::take(&mut self.paths)
    }

    /// Run as the standalone application.
    pub fn run(self) -> Result<(), slint::PlatformError> {
        let screen = workspaces::stegocode::create(self.protection, self.paths, self.prepared)?;
        screen.run()
    }

    /// Show the shared window in a host's event loop. Keep the returned handle alive until
    /// the session ends. The callback restores the viewer after the unsaved-work decision.
    pub fn open(
        &mut self,
        viewer: &slint::Window,
        appearance: Appearance,
        resume: impl Fn(Appearance) -> Result<(), slint::PlatformError> + 'static,
    ) -> Result<Workspace, slint::PlatformError> {
        let prepared = std::mem::take(&mut self.prepared);
        let screen = workspaces::stegocode::create(self.protection.clone(), Vec::new(), prepared)?;
        screen.show_for(viewer, appearance, resume)?;
        Ok(screen)
    }
}

/// Only presentation preferences cross the workspace boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Appearance {
    /// Slint palette number shared by the viewer and StegoCode.
    pub theme: i32,
    /// Whether to show the technical passport.
    pub advanced: bool,
    /// Whether the menu bar is visible.
    pub menu_visible: bool,
}
