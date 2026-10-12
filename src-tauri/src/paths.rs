//! Where the app keeps its files on this machine.
//!
//! The answer depends on the platform, and the shell is what knows the
//! platform: Tauri asks the OS on the desktop, and on Android the data
//! directory comes from the app's `Context`, not from anything Tauri owns. The
//! core only needs the answer. Resolved once at startup and handed in, so no
//! domain module has to reach back into the framework to find its own files.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct AppPaths {
    data_dir: PathBuf,
}

impl AppPaths {
    pub fn new(data_dir: PathBuf) -> Self {
        Self { data_dir }
    }

    /// The per-user directory the app owns: database, staged tools, caches.
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }
}
