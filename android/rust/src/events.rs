//! The core's two event ports, answered by one Kotlin listener.
//!
//! Mirrors `shell::events` in the desktop crate: the same coverage (every
//! [`music_core::events::AppEvent`] variant, every
//! [`music_core::player::PlayerEvents`] method), delivered as typed UniFFI
//! records instead of named JSON events. The records copy the core's types
//! field by field; nothing here decides anything.

use std::sync::Arc;

use music_core::downloads::Downloads;
use music_core::events::EventSink;
use music_core::{autoplay, covers, downloads, player, scanner, updater};

/// Implemented in Kotlin: the one stream every core event arrives on.
///
/// Called from core threads (the player's coordinator, the runtime's workers,
/// a scan's blocking thread), never the UI thread.
#[uniffi::export(with_foreign)]
pub trait Listener: Send + Sync {
    fn on_state(&self, status: PlayerStatus);
    fn on_progress(&self, progress: PlayerProgress);
    fn on_error(&self, message: String);
    fn on_queue(&self, queue: QueueState);
    /// The last track finished and nothing followed it.
    fn on_ended(&self);
    /// Everything the core announces outside the player.
    fn on_app_event(&self, event: AppEvent);
}

/// The core's [`EventSink`], answered by the Kotlin listener.
pub(crate) struct Sink(pub(crate) Arc<dyn Listener>);

impl EventSink for Sink {
    fn emit(&self, event: music_core::events::AppEvent) {
        self.0.on_app_event(event.into());
    }
}

/// The core's player port, answered by the Kotlin listener.
///
/// Holds the download queue for the same reason the desktop's does: caching
/// is shown in the download panel, so `caching` revises that snapshot and it
/// reaches Kotlin as [`AppEvent::DownloadActivity`].
#[derive(Clone)]
pub(crate) struct Bridge {
    pub(crate) listener: Arc<dyn Listener>,
    pub(crate) downloads: Downloads,
}

impl player::PlayerEvents for Bridge {
    fn state(&self, status: player::PlayerStatus) {
        self.listener.on_state(status.into());
    }
    fn progress(&self, progress: player::PlayerProgress) {
        self.listener.on_progress(progress.into());
    }
    fn error(&self, message: String) {
        self.listener.on_error(message);
    }
    fn queue(&self, queue: player::QueueState) {
        self.listener.on_queue(queue.into());
    }
    fn ended(&self) {
        self.listener.on_ended();
    }
    fn caching(&self, track_id: i64, title: Option<String>) {
        match title {
            Some(title) => downloads::caching_started(&self.downloads, track_id, title),
            None => downloads::caching_finished(&self.downloads, track_id),
        }
    }
}

// --- player ----------------------------------------------------------------

/// `music_core::player::PlaybackState`.
#[derive(uniffi::Enum)]
pub enum PlaybackState {
    Loading,
    Playing,
    Paused,
    Stopped,
}

impl From<player::PlaybackState> for PlaybackState {
    fn from(state: player::PlaybackState) -> Self {
        match state {
            player::PlaybackState::Loading => Self::Loading,
            player::PlaybackState::Playing => Self::Playing,
            player::PlaybackState::Paused => Self::Paused,
            player::PlaybackState::Stopped => Self::Stopped,
        }
    }
}

/// `music_core::player::RepeatMode`.
#[derive(uniffi::Enum)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl From<player::RepeatMode> for RepeatMode {
    fn from(mode: player::RepeatMode) -> Self {
        match mode {
            player::RepeatMode::Off => Self::Off,
            player::RepeatMode::All => Self::All,
            player::RepeatMode::One => Self::One,
        }
    }
}

/// The way back, for `Core::set_repeat`.
impl From<RepeatMode> for player::RepeatMode {
    fn from(mode: RepeatMode) -> Self {
        match mode {
            RepeatMode::Off => Self::Off,
            RepeatMode::All => Self::All,
            RepeatMode::One => Self::One,
        }
    }
}

/// `music_core::player::Sleep`, for `Core::set_sleep_timer`.
#[derive(uniffi::Enum)]
pub enum Sleep {
    /// After this many seconds from now.
    In { secs: f64 },
    /// When the track playing when it was set finishes.
    EndOfTrack,
}

impl From<Sleep> for player::Sleep {
    fn from(sleep: Sleep) -> Self {
        match sleep {
            Sleep::In { secs } => Self::In(secs),
            Sleep::EndOfTrack => Self::EndOfTrack,
        }
    }
}

/// The A-B loop of [`PlayerStatus`] (and of `Core::set_loop_points`), in
/// seconds from the start of the track.
#[derive(uniffi::Record)]
pub struct LoopPoints {
    pub start_secs: f64,
    pub end_secs: f64,
}

/// `music_core::player::PlayerStatus`.
#[derive(uniffi::Record)]
pub struct PlayerStatus {
    pub state: PlaybackState,
    pub track_id: Option<i64>,
    pub repeat: RepeatMode,
    pub shuffle: bool,
    pub volume: f32,
    pub muted: bool,
    pub context_length: u64,
    pub context_position: u64,
    pub manual_length: u64,
    pub loop_queue: bool,
    pub volume_ceiling_db: f32,
    pub target_lufs: f32,
    pub normalize: bool,
    pub gapless: bool,
    pub trim_silence: bool,
    pub track_gain_db: Option<f32>,
    pub stalled: bool,
    pub sleep_in_secs: Option<f64>,
    pub sleep_after_track: bool,
    pub loop_points: Option<LoopPoints>,
}

impl From<player::PlayerStatus> for PlayerStatus {
    fn from(s: player::PlayerStatus) -> Self {
        Self {
            state: s.state.into(),
            track_id: s.track_id,
            repeat: s.repeat.into(),
            shuffle: s.shuffle,
            volume: s.volume,
            muted: s.muted,
            context_length: s.context_length as u64,
            context_position: s.context_position as u64,
            manual_length: s.manual_length as u64,
            loop_queue: s.loop_queue,
            volume_ceiling_db: s.volume_ceiling_db,
            target_lufs: s.target_lufs,
            normalize: s.normalize,
            gapless: s.gapless,
            trim_silence: s.trim_silence,
            track_gain_db: s.track_gain_db,
            stalled: s.stalled,
            sleep_in_secs: s.sleep_in_secs,
            sleep_after_track: s.sleep_after_track,
            loop_points: s
                .loop_points
                .map(|(start_secs, end_secs)| LoopPoints { start_secs, end_secs }),
        }
    }
}

/// `music_core::player::PlayerProgress`.
#[derive(uniffi::Record)]
pub struct PlayerProgress {
    pub track_id: Option<i64>,
    pub position_secs: f64,
}

impl From<player::PlayerProgress> for PlayerProgress {
    fn from(p: player::PlayerProgress) -> Self {
        Self {
            track_id: p.track_id,
            position_secs: p.position_secs,
        }
    }
}

/// `music_core::player::QueueEntry`.
#[derive(uniffi::Record)]
pub struct QueueEntry {
    pub entry_id: Option<u64>,
    pub track_id: i64,
    pub title: String,
    pub artist: Option<String>,
    pub duration_secs: Option<i64>,
    pub state: String,
    pub source: String,
    pub cover_key: Option<String>,
    pub remote_thumbnail_url: Option<String>,
}

impl From<player::QueueEntry> for QueueEntry {
    fn from(e: player::QueueEntry) -> Self {
        Self {
            entry_id: e.entry_id,
            track_id: e.track_id,
            title: e.title,
            artist: e.artist,
            duration_secs: e.duration_secs,
            state: e.state,
            source: e.source,
            cover_key: e.cover_key,
            remote_thumbnail_url: e.remote_thumbnail_url,
        }
    }
}

/// `music_core::player::QueueState`.
#[derive(uniffi::Record)]
pub struct QueueState {
    pub current: Option<QueueEntry>,
    pub manual: Vec<QueueEntry>,
    pub up_next: Vec<QueueEntry>,
    pub context_name: Option<String>,
    pub context_remaining: u64,
}

impl From<player::QueueState> for QueueState {
    fn from(q: player::QueueState) -> Self {
        Self {
            current: q.current.map(Into::into),
            manual: q.manual.into_iter().map(Into::into).collect(),
            up_next: q.up_next.into_iter().map(Into::into).collect(),
            context_name: q.context_name,
            context_remaining: q.context_remaining as u64,
        }
    }
}

// --- app events --------------------------------------------------------------

/// `music_core::events::AppEvent`, each variant carrying its payload's fields.
///
/// Flattened rather than wrapping a record per variant: a Kotlin sealed-class
/// case named like the record it holds would shadow it.
#[derive(uniffi::Enum)]
pub enum AppEvent {
    /// `covers::CoverReady`.
    CoverReady { track_id: i64, cover_key: String },
    /// `downloads::Activity`: always the whole snapshot.
    DownloadActivity {
        jobs: Vec<DownloadJob>,
        groups: Vec<DownloadGroup>,
        caching: Vec<CachingTrack>,
    },
    /// `scanner::ScanProgress`.
    ScanProgress {
        folder: String,
        file: Option<String>,
        done: u64,
        total: u64,
    },
    ScanFinished,
    /// `updater::Status`.
    YtDlpStatus {
        version: Option<String>,
        channel: String,
        checked_at: Option<i64>,
        updating: bool,
        error: Option<String>,
        updated: bool,
    },
    /// `autoplay::RadioStatus`.
    RadioStatus {
        busy: bool,
        seeded_by: Option<String>,
        notice: Option<String>,
    },
}

impl From<music_core::events::AppEvent> for AppEvent {
    fn from(event: music_core::events::AppEvent) -> Self {
        use music_core::events::AppEvent as Core;
        match event {
            Core::CoverReady(covers::CoverReady { track_id, cover_key }) => {
                Self::CoverReady { track_id, cover_key }
            }
            Core::DownloadActivity(downloads::Activity { jobs, groups, caching }) => {
                Self::DownloadActivity {
                    jobs: jobs.into_iter().map(Into::into).collect(),
                    groups: groups.into_iter().map(Into::into).collect(),
                    caching: caching.into_iter().map(Into::into).collect(),
                }
            }
            Core::ScanProgress(scanner::ScanProgress { folder, file, done, total }) => {
                Self::ScanProgress { folder, file, done, total }
            }
            Core::ScanFinished => Self::ScanFinished,
            Core::YtDlpStatus(updater::Status {
                version,
                channel,
                checked_at,
                updating,
                error,
                updated,
            }) => Self::YtDlpStatus {
                version,
                channel: channel.to_string(),
                checked_at,
                updating,
                error,
                updated,
            },
            Core::RadioStatus(autoplay::RadioStatus { busy, seeded_by, notice }) => {
                Self::RadioStatus { busy, seeded_by, notice }
            }
        }
    }
}

/// `downloads::JobState`.
#[derive(uniffi::Enum)]
pub enum DownloadJobState {
    Queued,
    Running,
    Done,
    Failed,
}

impl From<downloads::JobState> for DownloadJobState {
    fn from(state: downloads::JobState) -> Self {
        match state {
            downloads::JobState::Queued => Self::Queued,
            downloads::JobState::Running => Self::Running,
            downloads::JobState::Done => Self::Done,
            downloads::JobState::Failed => Self::Failed,
        }
    }
}

/// `downloads::Job`.
#[derive(uniffi::Record)]
pub struct DownloadJob {
    pub id: u64,
    pub track_id: i64,
    pub title: String,
    pub artist: Option<String>,
    pub group_id: Option<u64>,
    pub state: DownloadJobState,
    pub error: Option<String>,
}

impl From<downloads::Job> for DownloadJob {
    fn from(j: downloads::Job) -> Self {
        Self {
            id: j.id,
            track_id: j.track_id,
            title: j.title,
            artist: j.artist,
            group_id: j.group_id,
            state: j.state.into(),
            error: j.error,
        }
    }
}

/// `downloads::Group`.
#[derive(uniffi::Record)]
pub struct DownloadGroup {
    pub id: u64,
    pub name: String,
}

impl From<downloads::Group> for DownloadGroup {
    fn from(g: downloads::Group) -> Self {
        Self { id: g.id, name: g.name }
    }
}

/// `downloads::Caching`: a track being filled into the streaming cache.
#[derive(uniffi::Record)]
pub struct CachingTrack {
    pub track_id: i64,
    pub title: String,
}

impl From<downloads::Caching> for CachingTrack {
    fn from(c: downloads::Caching) -> Self {
        Self {
            track_id: c.track_id,
            title: c.title,
        }
    }
}
