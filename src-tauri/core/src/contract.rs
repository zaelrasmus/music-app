//! The TypeScript contract for everything that crosses the UI boundary.
//!
//! Every type a command returns or takes, and every event payload, is declared
//! once in Rust and exported from here. It lives in the core rather than in a
//! shell so that every shell reads the same source of truth: the Tauri
//! frontend through these TypeScript files today, a Kotlin one later through
//! UniFFI from the very same definitions. A hand-written copy on the other
//! side of the boundary drifts silently; a generated one fails a test
//! (`tests/bindings.rs`) instead.
//!
//! Only the roots are listed. Each export pulls in what it depends on, so a
//! type that is only ever nested -- `Job` inside `Activity` -- needs no entry.

use std::io;
use std::path::Path;

use ts_rs::{Config, TS};

use crate::audio_cache::CacheStats;
use crate::autoplay::RadioStatus;
use crate::collections::{Collection, Expansion};
use crate::covers::CoverReady;
use crate::download_dir::{CacheMove, FolderReport, MoveReport};
use crate::downloads::Activity;
use crate::eq_presets::EqPreset;
use crate::history::{Play, PlayKind, PlaySource};
use crate::infer::{FolderGroup, TrackEdit, TrackProposal};
use crate::library::LibraryFolder;
use crate::lyrics::{Candidate, Lookup, TrackLyrics};
use crate::player::{OutputStatus, PlayerProgress, PlayerStatus, QueueState, RepeatMode, Sleep};
use crate::playlists::{AddOutcome, LibraryArtist, Playlist, PlaylistDetail, PlaylistSort};
use crate::providers::{Provider, ProviderInfo, SearchKind};
use crate::radio::Station;
use crate::scanner::{ScanProgress, ScanSummary};
use crate::search::{ArtistGroup, Direction, Sort, TagMode};
use crate::settings::{Resume, Settings};
use crate::sidecar::DecoderStatus;
use crate::tags::{Tag, TrackTag};
use crate::tracks::{ArtistLink, FileTags, Track};
use crate::transfer::{ExportSummary, ImportSummary};
use crate::updater::Status;
use crate::youtube::{Artist, SearchResult};

/// Writes one `.ts` file per boundary type into `dir`.
///
/// 64-bit integers are exported as `number`, not ts-rs's default `bigint`:
/// they reach the webview through `serde_json`, which writes them as plain
/// JSON numbers, and `JSON.parse` never produces a `bigint`.
pub fn export_bindings(dir: &Path) -> io::Result<()> {
    let cfg = Config::new().with_large_int("number").with_out_dir(dir);

    macro_rules! export {
        ($($ty:ty),* $(,)?) => {
            $(<$ty as TS>::export_all(&cfg).map_err(io::Error::other)?;)*
        };
    }

    export!(
        // Command results.
        CacheStats, Collection, Expansion, FolderReport, MoveReport, CacheMove, Activity,
        FolderGroup, TrackProposal, LibraryFolder, Candidate, Lookup, TrackLyrics, OutputStatus,
        Playlist, PlaylistDetail, AddOutcome, LibraryArtist, ProviderInfo, Station, ArtistGroup,
        Track, DecoderStatus, Tag, TrackTag, ArtistLink, FileTags, ScanSummary, Status, Artist,
        SearchResult, Settings, Resume, ExportSummary, ImportSummary, Play, EqPreset,
        // Command arguments.
        Provider, SearchKind, TrackEdit, RepeatMode, Sleep, PlaylistSort, TagMode, Sort,
        Direction, PlaySource, PlayKind,
        // Event payloads.
        CoverReady, ScanProgress, PlayerStatus, PlayerProgress, QueueState, RadioStatus,
    );
    Ok(())
}
