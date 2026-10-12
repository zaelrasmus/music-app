//! What the core announces, with no opinion about who is listening.
//!
//! The domain used to call `AppHandle::emit` wherever something changed, which
//! welded every one of those modules to a webview: a Kotlin or native shell
//! would have had to impersonate Tauri to hear that a scan finished. Now the
//! domain reports *what happened* as an [`AppEvent`], and each shell decides
//! *how to deliver it* -- the Tauri one turns it into the same named event
//! with the same JSON the frontend has always received (`shell::events` in
//! the `music-app` crate).
//!
//! Typed variants rather than a name and a `serde_json::Value`: the wire name
//! is a fact about one shell, and a shell that does not speak JSON at all
//! should not have to parse one back out.
//!
//! The player is the exception, and an older one: it reports through
//! [`crate::player::PlayerEvents`], a generic sink its coordinator calls on
//! every progress tick without a vtable. This port is for everything else,
//! where an `Arc<dyn ..>` costs nothing worth measuring.

use std::sync::Arc;

use crate::covers::CoverReady;
use crate::downloads::Activity;
use crate::scanner::ScanProgress;
use crate::autoplay::RadioStatus;
use crate::updater::Status;

/// Something the core wants the outside world to know.
#[derive(Debug, Clone)]
pub enum AppEvent {
    /// A kept track's artwork has been fetched and stored.
    CoverReady(CoverReady),
    /// The download panel changed. Always the whole snapshot -- downloads and
    /// background caching alike -- never a delta.
    DownloadActivity(Activity),
    /// A library scan read another file.
    ScanProgress(ScanProgress),
    /// A library scan completed, so anything showing tracks should refetch.
    ScanFinished,
    /// The yt-dlp updater's state changed.
    YtDlpStatus(Status),
    /// Autoplay started or finished fetching a station, has one ready, or has
    /// something to say about why it does not.
    RadioStatus(RadioStatus),
}

/// Where the core sends its [`AppEvent`]s.
///
/// Infallible on purpose. All but one emit site this replaced discarded the
/// result already, and the odd one out -- a scan reporting failure because
/// its "finished" notice did not go out -- was failing work that had in fact
/// finished. An announcement nobody heard is not a reason to fail the work it
/// announces.
pub trait EventSink: Send + Sync + 'static {
    fn emit(&self, event: AppEvent);
}

/// The handle the core holds. Cheap to clone and to hand to a spawned task.
pub type Events = Arc<dyn EventSink>;
