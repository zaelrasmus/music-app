//! The process-wide tokio runtime.
//!
//! The core owns the runtime instead of borrowing the shell's, so domain
//! modules never name the GUI framework and a different shell (a CLI, a test
//! harness) can host the same code. The Tauri shell is handed this runtime at
//! startup, so there is still exactly one.
//!
//! `spawn` and `spawn_blocking` go through the runtime's handle rather than
//! `tokio::spawn`, which panics outside a runtime context. Engine and watcher
//! threads are plain `std::thread`s and spawn work from there.

use std::future::Future;
use std::sync::OnceLock;

use tokio::runtime::{Handle, Runtime};
use tokio::task::JoinHandle;

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

/// Built on first use. `Runtime::new` is a multi-thread runtime with every
/// driver enabled, the same thing the shell would otherwise build for itself.
pub fn handle() -> &'static Handle {
    RUNTIME
        .get_or_init(|| Runtime::new().expect("failed to build the tokio runtime"))
        .handle()
}

pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    handle().spawn(future)
}

pub fn spawn_blocking<F, R>(func: F) -> JoinHandle<R>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    handle().spawn_blocking(func)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Engine, decoder and watcher threads are plain `std::thread`s with no
    // runtime context; spawning from them is the case that matters.
    #[test]
    fn spawn_works_from_a_thread_without_runtime_context() {
        let value = std::thread::spawn(|| {
            let task = spawn(async { 21 * 2 });
            handle().block_on(task).expect("task should complete")
        })
        .join()
        .unwrap();
        assert_eq!(value, 42);
    }

    #[test]
    fn spawn_blocking_works_from_a_thread_without_runtime_context() {
        let value = std::thread::spawn(|| {
            let task = spawn_blocking(|| "done");
            handle().block_on(task).expect("task should complete")
        })
        .join()
        .unwrap();
        assert_eq!(value, "done");
    }
}
