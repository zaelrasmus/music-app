//! Delivers the core's announcements to the webview as Tauri events.
//!
//! The names and payloads here are a contract with `src/lib/*.svelte.ts`,
//! which `listen`s for each by string. They are the exact strings the domain
//! modules used to emit themselves; moving them here changed who says them,
//! not what is said.

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, Runtime};

use music_core::downloads::Downloads;
use music_core::events::{AppEvent, EventSink};
use music_core::player::{PlayerEvents, PlayerProgress, PlayerStatus, QueueState};

pub const COVER_READY_EVENT: &str = "cover-ready";
/// Carries the whole snapshot, as the player and queue events do.
///
/// One event with everything beats several partial ones the frontend has to
/// stitch into a consistent view -- and this is small: a few dozen rows of
/// title and state.
pub const ACTIVITY_EVENT: &str = "download-activity";
pub const SCAN_PROGRESS_EVENT: &str = "scan-progress";
/// Emitted when a scan finishes so the frontend can refetch.
pub const SCAN_FINISHED_EVENT: &str = "scan-finished";
pub const YT_DLP_STATUS_EVENT: &str = "yt-dlp-status";

pub const PLAYER_STATE_EVENT: &str = "player-state";
pub const PLAYER_ERROR_EVENT: &str = "player-error";
pub const PLAYER_PROGRESS_EVENT: &str = "player-progress";
pub const PLAYER_QUEUE_EVENT: &str = "player-queue";
/// The queue ran out on its own.
///
/// Not the same as "playback stopped", which also covers pressing stop,
/// hitting an error, and being handed a queue that was empty to begin with.
/// This fires only where a track ended and there was nothing after it, which
/// is the one moment "and now play something similar" can mean anything.
pub const PLAYER_ENDED_EVENT: &str = "player-ended";

/// The event name and JSON payload an [`AppEvent`] goes out as.
///
/// Pure, so the wire contract can be pinned by a test without a running app.
fn wire(event: &AppEvent) -> (&'static str, Value) {
    match event {
        AppEvent::CoverReady(ready) => (COVER_READY_EVENT, json(ready)),
        AppEvent::DownloadActivity(activity) => (ACTIVITY_EVENT, json(activity)),
        AppEvent::ScanProgress(progress) => (SCAN_PROGRESS_EVENT, json(progress)),
        // `()`, as before: the frontend only cares that it happened.
        AppEvent::ScanFinished => (SCAN_FINISHED_EVENT, json(&())),
        AppEvent::YtDlpStatus(status) => (YT_DLP_STATUS_EVENT, json(status)),
    }
}

/// Plain data structs with derived `Serialize` do not fail to serialise; the
/// fallback exists so an event path never panics, not because it is expected.
fn json<T: Serialize>(payload: &T) -> Value {
    serde_json::to_value(payload).unwrap_or_default()
}

/// The [`EventSink`] the Tauri shell manages and hands to the core.
pub struct TauriEvents<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> TauriEvents<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        Self { app }
    }
}

impl<R: Runtime> EventSink for TauriEvents<R> {
    fn emit(&self, event: AppEvent) {
        let (name, payload) = wire(&event);
        let _ = self.app.emit(name, payload);
    }
}

/// The player's own sink, kept separate from [`EventSink`] for the reason
/// given on [`PlayerEvents`]: it is called on every progress tick and is
/// generic so the coordinator pays no vtable for it.
///
/// A newtype because the trait and `AppHandle` now live in other crates, and
/// the orphan rule forbids implementing one directly for the other.
pub struct TauriPlayerEvents<R: Runtime>(AppHandle<R>);

impl<R: Runtime> TauriPlayerEvents<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        Self(app)
    }
}

impl<R: Runtime> Clone for TauriPlayerEvents<R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<R: Runtime> PlayerEvents for TauriPlayerEvents<R> {
    fn state(&self, status: PlayerStatus) {
        let _ = self.0.emit(PLAYER_STATE_EVENT, status);
    }

    fn progress(&self, progress: PlayerProgress) {
        let _ = self.0.emit(PLAYER_PROGRESS_EVENT, progress);
    }

    fn error(&self, message: String) {
        let _ = self.0.emit(PLAYER_ERROR_EVENT, message);
    }

    fn queue(&self, queue: QueueState) {
        let _ = self.0.emit(PLAYER_QUEUE_EVENT, queue);
    }

    fn ended(&self) {
        let _ = self.0.emit(PLAYER_ENDED_EVENT, ());
    }

    /// Silent when the download state is not managed yet: this is an
    /// indicator, and nothing should fail because an indicator could not be
    /// updated.
    fn caching(&self, track_id: i64, title: Option<String>) {
        let Some(downloads) = self.0.try_state::<Downloads>() else {
            return;
        };

        match title {
            Some(title) => music_core::downloads::caching_started(&downloads, track_id, title),
            None => music_core::downloads::caching_finished(&downloads, track_id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use music_core::covers::CoverReady;
    use music_core::downloads::{Activity, Caching};
    use music_core::scanner::ScanProgress;
    use music_core::updater::Status;
    use serde_json::to_value;

    /// The names the frontend `listen`s for. Copied from the code that emitted
    /// them before the port existed and checked against `src/lib/*.svelte.ts`;
    /// changing one here without changing the frontend silences a feature.
    #[test]
    fn every_event_keeps_its_wire_name_and_payload() {
        let cover = CoverReady {
            track_id: 7,
            cover_key: "abc".into(),
        };
        let activity = Activity {
            caching: vec![Caching {
                track_id: 3,
                title: "Song".into(),
            }],
            ..Activity::default()
        };
        let progress = ScanProgress {
            folder: "D:/Music".into(),
            file: Some("a.flac".into()),
            done: 1,
            total: 2,
        };
        let status = Status {
            version: Some("2025.01.01".into()),
            ..Status::default()
        };

        let cases = [
            (AppEvent::CoverReady(cover.clone()), "cover-ready", to_value(&cover).unwrap()),
            (
                AppEvent::DownloadActivity(activity.clone()),
                "download-activity",
                to_value(&activity).unwrap(),
            ),
            (AppEvent::ScanProgress(progress.clone()), "scan-progress", to_value(&progress).unwrap()),
            (AppEvent::ScanFinished, "scan-finished", to_value(()).unwrap()),
            (AppEvent::YtDlpStatus(status.clone()), "yt-dlp-status", to_value(&status).unwrap()),
        ];

        for (event, name, payload) in cases {
            assert_eq!(wire(&event), (name, payload));
        }
    }
}
