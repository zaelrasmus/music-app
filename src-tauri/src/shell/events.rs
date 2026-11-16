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
/// Autoplay's state for the settings panel, plus a one-off notice when there
/// is something to say about why nothing more will play.
pub const RADIO_STATUS_EVENT: &str = "radio-status";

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
/// A play counted and is in the history. No payload: a list of plays reloads.
pub const PLAYER_PLAYED_EVENT: &str = "player-played";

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
        AppEvent::RadioStatus(status) => (RADIO_STATUS_EVENT, json(status)),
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

    fn played(&self) {
        let _ = self.0.emit(PLAYER_PLAYED_EVENT, ());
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
    use music_core::autoplay::RadioStatus;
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

        let radio = RadioStatus {
            busy: false,
            seeded_by: Some("Seed Song".into()),
            notice: Some("Nothing more to play: offline".into()),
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
            (AppEvent::RadioStatus(radio.clone()), "radio-status", to_value(&radio).unwrap()),
        ];

        for (event, name, payload) in cases {
            assert_eq!(wire(&event), (name, payload));
        }
    }

    /// One wire event: its name and the TypeScript type of its payload.
    struct Contract {
        name: &'static str,
        payload: &'static str,
    }

    /// The payload is read off the variant's constructor, so it cannot name a
    /// type the variant does not carry.
    fn app<T>(name: &'static str, _variant: fn(T) -> AppEvent) -> Contract {
        Contract { name, payload: ts_name::<T>() }
    }

    /// Likewise off the [`PlayerEvents`] method that emits it.
    fn player<T>(
        name: &'static str,
        _method: fn(&Player, T),
    ) -> Contract {
        Contract { name, payload: ts_name::<T>() }
    }

    /// The name ts-rs exports a type under: its own, unrenamed. `()` goes out
    /// as JSON `null`.
    fn ts_name<T>() -> &'static str {
        match std::any::type_name::<T>() {
            "()" => "null",
            "alloc::string::String" => "string",
            path => path.rsplit("::").next().unwrap(),
        }
    }

    type Player = TauriPlayerEvents<tauri::Wry>;

    fn contract() -> Vec<Contract> {
        vec![
            app(COVER_READY_EVENT, AppEvent::CoverReady),
            app(ACTIVITY_EVENT, AppEvent::DownloadActivity),
            app(SCAN_PROGRESS_EVENT, AppEvent::ScanProgress),
            // A unit variant has no constructor to read: `wire` sends `()`.
            Contract { name: SCAN_FINISHED_EVENT, payload: "null" },
            app(YT_DLP_STATUS_EVENT, AppEvent::YtDlpStatus),
            app(RADIO_STATUS_EVENT, AppEvent::RadioStatus),
            player(PLAYER_STATE_EVENT, Player::state),
            player(PLAYER_ERROR_EVENT, Player::error),
            player(PLAYER_PROGRESS_EVENT, Player::progress),
            player(PLAYER_QUEUE_EVENT, Player::queue),
            // Takes no payload to read: `ended` emits `()`.
            Contract { name: PLAYER_ENDED_EVENT, payload: "null" },
            // Likewise `played`.
            Contract { name: PLAYER_PLAYED_EVENT, payload: "null" },
        ]
    }

    /// `src/lib/bindings/events.ts`: every event name the frontend may
    /// `listen` for, and the payload each carries.
    fn render_events_ts() -> String {
        let contract = contract();
        let mut out = String::from(
            "// Generated by src-tauri/src/shell/events.rs (cargo test -p music-app --lib). \
             Do not edit this file manually.\n",
        );

        let mut imports: Vec<_> = contract
            .iter()
            .map(|event| event.payload)
            .filter(|payload| !matches!(*payload, "null" | "string"))
            .collect();
        imports.sort();
        imports.dedup();
        for name in imports {
            out += &format!("import type {{ {name} }} from \"./{name}\";\n");
        }

        out += "\nexport const EVENTS = {\n";
        for event in &contract {
            out += &format!("  {}: \"{}\",\n", camel_case(event.name), event.name);
        }
        out += "} as const;\n\nexport type EventPayloads = {\n";
        for event in &contract {
            out += &format!("  \"{}\": {};\n", event.name, event.payload);
        }
        out += "};\n";
        out
    }

    fn camel_case(kebab: &str) -> String {
        let mut parts = kebab.split('-');
        let mut out = parts.next().unwrap_or_default().to_string();
        for part in parts {
            let mut chars = part.chars();
            out.extend(chars.next().map(|c| c.to_ascii_uppercase()));
            out += chars.as_str();
        }
        out
    }

    #[test]
    fn the_event_contract_names_every_event_once() {
        let mut names: Vec<_> = contract().iter().map(|event| event.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 12);
    }

    /// The committed `events.ts` must match the constants above. Run with
    /// `UPDATE_BINDINGS=1` to regenerate after an intended change.
    #[test]
    fn committed_event_contract_is_fresh() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../src/lib/bindings/events.ts");
        let rendered = render_events_ts();

        if std::env::var("UPDATE_BINDINGS").is_ok_and(|value| value == "1") {
            std::fs::write(&path, rendered).unwrap();
            return;
        }

        let committed = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        assert_eq!(
            rendered, committed,
            "src/lib/bindings/events.ts is stale; rerun with UPDATE_BINDINGS=1 \
             (cargo test -p music-app --lib) and commit the result"
        );
    }
}
