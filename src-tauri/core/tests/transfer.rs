//! Export and import of `.musicapp` files, through the public functions only.
//!
//! Every test runs against real SQLite files with the real migrations: what is
//! worth protecting here is that a library survives the trip -- order, rules,
//! exclusions, covers and the in-library flag -- and that a bad file changes
//! nothing.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use music_core::covers::CoverStore;
use music_core::transfer::{export_library, export_playlist, import_file};
use serde_json::{json, Value};
use sqlx::SqlitePool;

struct Fixture {
    pool: SqlitePool,
    covers: CoverStore,
    base: PathBuf,
}

async fn fixture(name: &str) -> Fixture {
    let base = std::env::temp_dir().join(format!("music-app-transfer-{name}"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let db = music_core::db::init(&base.join("db")).await.unwrap();
    let covers = CoverStore::new(base.join("covers"));
    Fixture {
        pool: db.pool,
        covers,
        base,
    }
}

const YT_A: &str = "dQw4w9WgXcQ";
const YT_B: &str = "kJQP7kiw5Fk";
const YT_C: &str = "9bZkp7q19f0";
const YT_D: &str = "OPf0YbXqDm0";
const SC_A: &str = "199428706";
const SC_B: &str = "302214918";

fn url_of(source: &str, remote_id: &str) -> String {
    match source {
        "youtube" => format!("https://www.youtube.com/watch?v={remote_id}"),
        _ => format!("https://soundcloud.com/someone/{remote_id}"),
    }
}

/// A saved remote track with every exported column filled.
async fn remote(
    pool: &SqlitePool,
    source: &str,
    remote_id: &str,
    uploader: &str,
    in_library: bool,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO tracks (
             source, title, artist, album, duration_secs, state,
             remote_id, remote_url, remote_uploader, remote_title,
             remote_thumbnail_url, remote_channel_url, remote_artists,
             uploaded_at, in_library, date_added
         )
         VALUES (?, ?, ?, 'An Album', 201, 'saved', ?, ?, ?, ?,
                 'https://i.ytimg.com/vi/x/hq.jpg', ?, '[{\"name\":\"A\"},{\"name\":\"B\"}]',
                 1600000000, ?, 1700000000)
         RETURNING id",
    )
    .bind(source)
    .bind(format!("Title {remote_id}"))
    .bind(uploader)
    .bind(remote_id)
    .bind(url_of(source, remote_id))
    .bind(uploader)
    .bind(format!("Provider title {remote_id}"))
    .bind(format!("https://www.youtube.com/@{remote_id}"))
    .bind(in_library)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn local(pool: &SqlitePool, name: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO tracks (source, title, local_path, state)
         VALUES ('local', ?, ?, 'present') RETURNING id",
    )
    .bind(name)
    .bind(format!("D:\\music\\{name}.mp3"))
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn playlist(pool: &SqlitePool, name: &str) -> i64 {
    music_core::playlists::create_playlist(pool, name.to_string())
        .await
        .unwrap()
        .id
}

async fn add(pool: &SqlitePool, playlist: i64, tracks: &[i64]) {
    music_core::playlists::add_tracks(pool, playlist, tracks.to_vec())
        .await
        .unwrap();
}

/// A rule written directly: the public path also looks for an avatar over the
/// network, which a test has no business doing.
async fn rule(pool: &SqlitePool, playlist: i64, label: &str) {
    sqlx::query(
        "INSERT INTO playlist_artist_rules (playlist_id, artist_key, label, avatar_url, added_at)
         VALUES (?, lower(?), ?, 'https://i.ytimg.com/avatar.jpg', 1650000000)",
    )
    .bind(playlist)
    .bind(label)
    .bind(label)
    .execute(pool)
    .await
    .unwrap();
}

/// An ordering row for a rule match, appended at the end.
async fn rule_row(pool: &SqlitePool, playlist: i64, track: i64) {
    sqlx::query(
        "INSERT INTO playlist_tracks (playlist_id, track_id, position, by_rule, added_at)
         VALUES (?1, ?2,
                 (SELECT COALESCE(MAX(position), -1) + 1 FROM playlist_tracks WHERE playlist_id = ?1),
                 1, 1660000000)",
    )
    .bind(playlist)
    .bind(track)
    .execute(pool)
    .await
    .unwrap();
}

async fn set_cover(fx: &Fixture, playlist: i64) {
    let file = fx.base.join("picked.png");
    image::RgbImage::from_pixel(16, 16, image::Rgb([200, 40, 90]))
        .save(&file)
        .unwrap();
    music_core::covers::set_playlist_cover(
        &fx.pool,
        &fx.covers,
        playlist,
        file.to_string_lossy().into_owned(),
    )
    .await
    .unwrap();
}

async fn sync_id(pool: &SqlitePool, playlist: i64) -> String {
    sqlx::query_scalar("SELECT sync_id FROM playlists WHERE id = ?")
        .bind(playlist)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn playlist_by_sync_id(pool: &SqlitePool, sync_id: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM playlists WHERE sync_id = ?")
        .bind(sync_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// `source:remote_id` for a track id, or `local:<path>`.
async fn reference(pool: &SqlitePool, track: i64) -> String {
    sqlx::query_scalar(
        "SELECT source || ':' || COALESCE(remote_id, local_path) FROM tracks WHERE id = ?",
    )
    .bind(track)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// The stored order as `(reference, position, by_rule, added_at)`.
async fn order(pool: &SqlitePool, playlist: i64) -> Vec<(String, i64, bool, i64)> {
    sqlx::query_as(
        "SELECT t.source || ':' || COALESCE(t.remote_id, t.local_path), pt.position,
                pt.by_rule = 1, pt.added_at
         FROM playlist_tracks pt JOIN tracks t ON t.id = pt.track_id
         WHERE pt.playlist_id = ? ORDER BY pt.position",
    )
    .bind(playlist)
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn rules(pool: &SqlitePool, playlist: i64) -> Vec<(String, String, Option<String>, i64)> {
    sqlx::query_as(
        "SELECT artist_key, label, avatar_url, added_at FROM playlist_artist_rules
         WHERE playlist_id = ? ORDER BY artist_key",
    )
    .bind(playlist)
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn excluded(pool: &SqlitePool, playlist: i64) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT t.source || ':' || t.remote_id
         FROM playlist_excluded_tracks e JOIN tracks t ON t.id = e.track_id
         WHERE e.playlist_id = ? ORDER BY 1",
    )
    .bind(playlist)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// What a playlist shows, as references.
async fn members(pool: &SqlitePool, playlist: i64) -> Vec<String> {
    let tracks =
        music_core::playlists::playlist_tracks(pool, playlist, None, None, None, None, None)
            .await
            .unwrap();
    let mut refs = Vec::new();
    for track in tracks {
        refs.push(reference(pool, track.id).await);
    }
    refs
}

/// Every remote track, every exported column, as one JSON line each.
async fn remote_rows(pool: &SqlitePool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT json_object(
             'source', source, 'remote_id', remote_id, 'remote_url', remote_url,
             'title', title, 'artist', artist, 'album', album,
             'duration_secs', duration_secs, 'remote_uploader', remote_uploader,
             'remote_title', remote_title, 'remote_thumbnail_url', remote_thumbnail_url,
             'remote_channel_url', remote_channel_url, 'remote_artists', remote_artists,
             'uploaded_at', uploaded_at, 'in_library', in_library,
             'date_added', date_added, 'state', state)
         FROM tracks WHERE source <> 'local' ORDER BY source, remote_id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn count(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn counts(pool: &SqlitePool) -> [i64; 5] {
    [
        count(pool, "tracks").await,
        count(pool, "playlists").await,
        count(pool, "playlist_tracks").await,
        count(pool, "playlist_artist_rules").await,
        count(pool, "playlist_excluded_tracks").await,
    ]
}

fn read_manifest(path: &Path) -> Value {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    let mut json = String::new();
    zip.by_name("manifest.json")
        .unwrap()
        .read_to_string(&mut json)
        .unwrap();
    serde_json::from_str(&json).unwrap()
}

fn zip_entries(path: &Path) -> Vec<String> {
    let zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    zip.file_names().map(|name| name.unwrap().into_owned()).collect()
}

/// Writes a zip holding exactly `entries`.
fn write_zip(path: &Path, entries: &[(&str, &[u8])]) {
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    for (name, bytes) in entries {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

/// Every object key anywhere in `value`.
fn keys(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                into.push(key.clone());
                keys(child, into);
            }
        }
        Value::Array(items) => items.iter().for_each(|child| keys(child, into)),
        _ => {}
    }
}

fn track_refs(manifest: &Value) -> Vec<String> {
    let mut refs: Vec<String> = manifest["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| format!("{}:{}", t["source"].as_str().unwrap(), t["remote_id"].as_str().unwrap()))
        .collect();
    refs.sort();
    refs
}

// --- export ----------------------------------------------------------------

/// S1, S2, S3, S6.
#[tokio::test]
async fn library_export_carries_remote_tracks_and_leaves_local_ones_out() {
    let fx = fixture("library-export").await;
    let pool = &fx.pool;

    let a = remote(pool, "youtube", YT_A, "Uploader A", true).await;
    remote(pool, "soundcloud", SC_A, "Uploader B", true).await;
    let only_in_playlist = remote(pool, "youtube", YT_C, "Uploader C", false).await;
    remote(pool, "youtube", YT_D, "Unrelated", false).await;
    let file = local(pool, "local-song").await;

    let mix = playlist(pool, "Mix").await;
    add(pool, mix, &[a, file, only_in_playlist]).await;
    set_cover(&fx, mix).await;

    let path = fx.base.join("library.musicapp");
    let summary = export_library(pool, &fx.covers, &path).await.unwrap();

    assert_eq!(summary.tracks, 3);
    assert_eq!(summary.playlists, 1);
    assert_eq!(summary.skipped_local, 1);
    assert!(!fx.base.join("library.musicapp.part").exists());

    let manifest = read_manifest(&path);
    assert_eq!(manifest["format"], "music-app-export");
    assert_eq!(manifest["version"], 1);
    assert_eq!(manifest["scope"], "library");
    assert_eq!(manifest["skipped_local"], 1);
    assert_eq!(
        track_refs(&manifest),
        vec![
            format!("soundcloud:{SC_A}"),
            format!("youtube:{YT_C}"),
            format!("youtube:{YT_A}"),
        ]
    );

    let mut all_keys = Vec::new();
    keys(&manifest, &mut all_keys);
    for banned in ["id", "track_id", "playlist_id", "local_path", "cover_key"] {
        assert!(!all_keys.iter().any(|k| k == banned), "manifest carries `{banned}`");
    }

    let entry = &manifest["playlists"][0];
    assert_eq!(entry["sync_id"], Value::String(sync_id(pool, mix).await));
    assert_eq!(entry["name"], "Mix");
    let order: Vec<&str> = entry["order"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["track"].as_str().unwrap())
        .collect();
    assert_eq!(order, vec![format!("youtube:{YT_A}"), format!("youtube:{YT_C}")]);

    let cover = entry["cover"].as_str().unwrap();
    assert!(cover.starts_with("covers/"));
    assert!(zip_entries(&path).contains(&cover.to_string()));
}

/// S1, S3: one playlist, with what its rule matches and what it excludes.
#[tokio::test]
async fn playlist_export_holds_only_that_playlist_and_its_tracks() {
    let fx = fixture("playlist-export").await;
    let pool = &fx.pool;

    let hand = remote(pool, "youtube", YT_A, "Someone", true).await;
    let matched = remote(pool, "youtube", YT_B, "Rule Artist", true).await;
    let removed = remote(pool, "soundcloud", SC_A, "Rule Artist", true).await;
    let elsewhere = remote(pool, "youtube", YT_C, "Other", true).await;

    let mix = playlist(pool, "Mix").await;
    add(pool, mix, &[hand]).await;
    rule(pool, mix, "Rule Artist").await;
    rule_row(pool, mix, matched).await;
    music_core::playlists::remove_track_from_playlist(pool, mix, removed)
        .await
        .unwrap();

    let other = playlist(pool, "Other").await;
    add(pool, other, &[elsewhere]).await;

    let path = fx.base.join("mix.musicapp");
    let summary = export_playlist(pool, &fx.covers, mix, &path).await.unwrap();
    assert_eq!(summary.tracks, 3);
    assert_eq!(summary.playlists, 1);
    assert_eq!(summary.skipped_local, 0);

    let manifest = read_manifest(&path);
    assert_eq!(manifest["scope"], "playlist");
    assert_eq!(
        track_refs(&manifest),
        vec![
            format!("soundcloud:{SC_A}"),
            format!("youtube:{YT_A}"),
            format!("youtube:{YT_B}"),
        ]
    );

    let playlists = manifest["playlists"].as_array().unwrap();
    assert_eq!(playlists.len(), 1);
    let entry = &playlists[0];
    assert_eq!(entry["name"], "Mix");
    assert_eq!(entry["cover"], Value::Null);
    assert_eq!(entry["rules"][0]["artist_key"], "rule artist");
    assert_eq!(entry["rules"][0]["label"], "Rule Artist");
    assert_eq!(entry["excluded"], json!([format!("soundcloud:{SC_A}")]));
    assert_eq!(entry["order"][0]["track"], format!("youtube:{YT_A}"));
    assert_eq!(entry["order"][0]["by_rule"], false);
    assert_eq!(entry["order"][1]["track"], format!("youtube:{YT_B}"));
    assert_eq!(entry["order"][1]["by_rule"], true);
    assert_eq!(entry["order"][1]["added_at"], 1660000000);
}

#[tokio::test]
async fn exporting_a_missing_playlist_writes_nothing() {
    let fx = fixture("playlist-missing").await;

    let path = fx.base.join("gone.musicapp");
    let error = export_playlist(&fx.pool, &fx.covers, 4242, &path)
        .await
        .unwrap_err();

    assert_eq!(error, "That playlist no longer exists.");
    assert!(!path.exists());
}

// --- import ----------------------------------------------------------------

/// A library worth carrying: a playlist with a cover, hand rows, a rule with
/// an ordering row, an exclusion, a local track, and a track that is only in
/// the playlist.
async fn rich_library(fx: &Fixture) -> i64 {
    let pool = &fx.pool;

    let a = remote(pool, "youtube", YT_A, "Someone", true).await;
    let only_in_playlist = remote(pool, "soundcloud", SC_B, "Someone Else", false).await;
    let matched = remote(pool, "youtube", YT_B, "Rule Artist", true).await;
    let removed = remote(pool, "soundcloud", SC_A, "Rule Artist", true).await;
    remote(pool, "youtube", YT_C, "Rule Artist", true).await;
    let file = local(pool, "local-song").await;

    // Edited display copy and a date of its own, so the import has something
    // that is not the default to carry.
    sqlx::query("UPDATE tracks SET title = 'Edited', album = NULL, date_added = 1234 WHERE id = ?")
        .bind(a)
        .execute(pool)
        .await
        .unwrap();

    let mix = playlist(pool, "Mix").await;
    sqlx::query(
        "UPDATE playlists SET created_at = 1111, source = 'youtube',
             source_url = 'https://www.youtube.com/playlist?list=PL123'
         WHERE id = ?",
    )
    .bind(mix)
    .execute(pool)
    .await
    .unwrap();
    add(pool, mix, &[only_in_playlist, file, a]).await;
    rule(pool, mix, "Rule Artist").await;
    rule_row(pool, mix, matched).await;
    music_core::playlists::remove_track_from_playlist(pool, mix, removed)
        .await
        .unwrap();
    set_cover(fx, mix).await;

    let plain = playlist(pool, "Plain").await;
    add(pool, plain, &[a]).await;

    mix
}

/// S1, S3, S4.
#[tokio::test]
async fn a_round_trip_lands_the_library_as_it_left() {
    let from = fixture("round-trip-from").await;
    let to = fixture("round-trip-to").await;
    let mix = rich_library(&from).await;

    let path = from.base.join("library.musicapp");
    export_library(&from.pool, &from.covers, &path).await.unwrap();

    let summary = import_file(&to.pool, &to.covers, &path).await.unwrap();
    assert_eq!(summary.tracks_added, 5);
    assert_eq!(summary.tracks_updated, 0);
    assert_eq!(summary.playlists_created, 2);
    assert_eq!(summary.playlists_replaced, 0);
    assert_eq!(summary.skipped_local, 1);

    // Every exported column, as exported.
    assert_eq!(remote_rows(&to.pool).await, remote_rows(&from.pool).await);

    let sync = sync_id(&from.pool, mix).await;
    let landed = playlist_by_sync_id(&to.pool, &sync).await;

    let row = |pool: &SqlitePool, id: i64| {
        let pool = pool.clone();
        async move {
            sqlx::query_as::<_, (String, i64, Option<String>, Option<String>)>(
                "SELECT name, created_at, source, source_url FROM playlists WHERE id = ?",
            )
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    assert_eq!(row(&to.pool, landed).await, row(&from.pool, mix).await);

    // The order, with the local row dropped and positions dense again.
    let expected: Vec<(String, i64, bool, i64)> = order(&from.pool, mix)
        .await
        .into_iter()
        .filter(|(track, ..)| !track.starts_with("local:"))
        .enumerate()
        .map(|(position, (track, _, by_rule, added_at))| (track, position as i64, by_rule, added_at))
        .collect();
    assert_eq!(expected.len(), 3);
    assert_eq!(order(&to.pool, landed).await, expected);

    assert_eq!(rules(&to.pool, landed).await, rules(&from.pool, mix).await);
    assert_eq!(excluded(&to.pool, landed).await, excluded(&from.pool, mix).await);

    let source_members: Vec<String> = members(&from.pool, mix)
        .await
        .into_iter()
        .filter(|track| !track.starts_with("local:"))
        .collect();
    assert_eq!(members(&to.pool, landed).await, source_members);
    assert_eq!(source_members.len(), 4, "hand rows, the rule row and a plain match");

    let cover: Option<String> = sqlx::query_scalar("SELECT cover_key FROM playlists WHERE id = ?")
        .bind(landed)
        .fetch_one(&to.pool)
        .await
        .unwrap();
    assert!(to.covers.path(&cover.unwrap()).is_file());
}

/// S8: the same file twice is the same library, not twice the library.
#[tokio::test]
async fn importing_the_same_file_twice_duplicates_nothing() {
    let from = fixture("twice-from").await;
    let to = fixture("twice-to").await;
    rich_library(&from).await;

    let path = from.base.join("library.musicapp");
    export_library(&from.pool, &from.covers, &path).await.unwrap();

    import_file(&to.pool, &to.covers, &path).await.unwrap();
    let after_first = counts(&to.pool).await;
    let rows_first = remote_rows(&to.pool).await;

    let summary = import_file(&to.pool, &to.covers, &path).await.unwrap();
    assert_eq!(summary.tracks_added, 0);
    assert_eq!(summary.tracks_updated, 5);
    assert_eq!(summary.playlists_created, 0);
    assert_eq!(summary.playlists_replaced, 2);

    assert_eq!(counts(&to.pool).await, after_first);
    assert_eq!(remote_rows(&to.pool).await, rows_first);
}

/// S5: matched by `sync_id`, never by name.
#[tokio::test]
async fn the_same_sync_id_is_replaced_and_the_same_name_is_left_alone() {
    let from = fixture("replace-from").await;
    let to = fixture("replace-to").await;

    let a = remote(&from.pool, "youtube", YT_A, "Someone", true).await;
    let b = remote(&from.pool, "youtube", YT_B, "Someone", true).await;
    let kept = playlist(&from.pool, "Kept Name").await;
    add(&from.pool, kept, &[b, a]).await;
    let chill = playlist(&from.pool, "Chill").await;
    add(&from.pool, chill, &[a]).await;

    // On the target: the first playlist under an older name and other tracks,
    // and an unrelated playlist that happens to share the second one's name.
    let c = remote(&to.pool, "youtube", YT_C, "Other", true).await;
    let stale = playlist(&to.pool, "Old Name").await;
    add(&to.pool, stale, &[c]).await;
    sqlx::query("UPDATE playlists SET sync_id = ?, play_count = 7 WHERE id = ?")
        .bind(sync_id(&from.pool, kept).await)
        .bind(stale)
        .execute(&to.pool)
        .await
        .unwrap();
    let namesake = playlist(&to.pool, "Chill").await;
    add(&to.pool, namesake, &[c]).await;

    let path = from.base.join("library.musicapp");
    export_library(&from.pool, &from.covers, &path).await.unwrap();
    let summary = import_file(&to.pool, &to.covers, &path).await.unwrap();
    assert_eq!(summary.playlists_replaced, 1);
    assert_eq!(summary.playlists_created, 1);

    // Replaced in place: same row, the file's name and tracks, its own plays.
    let replaced = playlist_by_sync_id(&to.pool, &sync_id(&from.pool, kept).await).await;
    assert_eq!(replaced, stale);
    let (name, plays): (String, i64) =
        sqlx::query_as("SELECT name, play_count FROM playlists WHERE id = ?")
            .bind(stale)
            .fetch_one(&to.pool)
            .await
            .unwrap();
    assert_eq!(name, "Kept Name");
    assert_eq!(plays, 7);
    assert_eq!(
        members(&to.pool, stale).await,
        vec![format!("youtube:{YT_B}"), format!("youtube:{YT_A}")]
    );

    // The namesake is untouched, and the file's "Chill" arrived beside it.
    assert_eq!(members(&to.pool, namesake).await, vec![format!("youtube:{YT_C}")]);
    assert_eq!(sync_id(&to.pool, namesake).await.len(), 32);
    let created = playlist_by_sync_id(&to.pool, &sync_id(&from.pool, chill).await).await;
    assert_ne!(created, namesake);
    assert_eq!(members(&to.pool, created).await, vec![format!("youtube:{YT_A}")]);

    let chills: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM playlists WHERE name = 'Chill'")
        .fetch_one(&to.pool)
        .await
        .unwrap();
    assert_eq!(chills, 2);
}

/// A description stays on this device, as a pin does: the file carries none,
/// so replacing a playlist keeps the one it had, and a new one arrives without.
#[tokio::test]
async fn replacing_a_playlist_keeps_its_description() {
    let from = fixture("describe-from").await;
    let to = fixture("describe-to").await;

    let a = remote(&from.pool, "youtube", YT_A, "Someone", true).await;
    let kept = playlist(&from.pool, "Kept").await;
    add(&from.pool, kept, &[a]).await;
    let fresh = playlist(&from.pool, "Fresh").await;
    for id in [kept, fresh] {
        music_core::playlists::set_playlist_description(&from.pool, id, "From the file".into())
            .await
            .unwrap();
    }

    let stale = playlist(&to.pool, "Old Name").await;
    sqlx::query("UPDATE playlists SET sync_id = ? WHERE id = ?")
        .bind(sync_id(&from.pool, kept).await)
        .bind(stale)
        .execute(&to.pool)
        .await
        .unwrap();
    music_core::playlists::set_playlist_description(&to.pool, stale, "Mine".into())
        .await
        .unwrap();

    let path = from.base.join("library.musicapp");
    export_library(&from.pool, &from.covers, &path).await.unwrap();
    let summary = import_file(&to.pool, &to.covers, &path).await.unwrap();
    assert_eq!(summary.playlists_replaced, 1);
    assert_eq!(summary.playlists_created, 1);

    let description = |id: i64| {
        sqlx::query_scalar::<_, Option<String>>("SELECT description FROM playlists WHERE id = ?")
            .bind(id)
            .fetch_one(&to.pool)
    };
    assert_eq!(description(stale).await.unwrap().as_deref(), Some("Mine"));
    let created = playlist_by_sync_id(&to.pool, &sync_id(&from.pool, fresh).await).await;
    assert_eq!(description(created).await.unwrap(), None);
}

/// S4, S8: the file's text wins, but it never takes a track out of the library.
#[tokio::test]
async fn import_never_lowers_in_library_and_the_files_title_wins() {
    let from = fixture("flags-from").await;
    let to = fixture("flags-to").await;

    // Exported as not in the library (only in a playlist) ...
    let a = remote(&from.pool, "youtube", YT_A, "Someone", false).await;
    // ... and exported as in it.
    let b = remote(&from.pool, "youtube", YT_B, "Someone", true).await;
    sqlx::query("UPDATE tracks SET date_added = 777 WHERE id = ?")
        .bind(b)
        .execute(&from.pool)
        .await
        .unwrap();
    let mix = playlist(&from.pool, "Mix").await;
    add(&from.pool, mix, &[a]).await;

    // On the target A is in the library, renamed by the user; B is not.
    let a_there = remote(&to.pool, "youtube", YT_A, "Someone", true).await;
    sqlx::query("UPDATE tracks SET title = 'User Edit', date_added = 100 WHERE id = ?")
        .bind(a_there)
        .execute(&to.pool)
        .await
        .unwrap();
    let b_there = remote(&to.pool, "youtube", YT_B, "Someone", false).await;
    sqlx::query("UPDATE tracks SET date_added = 5 WHERE id = ?")
        .bind(b_there)
        .execute(&to.pool)
        .await
        .unwrap();

    let path = from.base.join("library.musicapp");
    export_library(&from.pool, &from.covers, &path).await.unwrap();
    let summary = import_file(&to.pool, &to.covers, &path).await.unwrap();
    assert_eq!(summary.tracks_added, 0);
    assert_eq!(summary.tracks_updated, 2);

    let state = |id: i64| {
        let pool = to.pool.clone();
        async move {
            sqlx::query_as::<_, (String, bool, i64)>(
                "SELECT title, in_library = 1, date_added FROM tracks WHERE id = ?",
            )
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    assert_eq!(state(a_there).await, (format!("Title {YT_A}"), true, 100));
    assert_eq!(state(b_there).await, (format!("Title {YT_B}"), true, 777));
}

/// A manifest built by hand, valid as given.
fn manifest() -> Value {
    json!({
        "format": "music-app-export",
        "version": 1,
        "exported_at": 1700000000,
        "scope": "playlist",
        "skipped_local": 0,
        "tracks": [{
            "source": "youtube",
            "remote_id": YT_D,
            "remote_url": url_of("youtube", YT_D),
            "title": "Hand Built",
            "artist": null,
            "album": null,
            "duration_secs": 180,
            "remote_uploader": null,
            "remote_title": null,
            "remote_thumbnail_url": null,
            "remote_channel_url": null,
            "remote_artists": null,
            "uploaded_at": null,
            "in_library": true,
            "date_added": 1700000000
        }],
        "playlists": [{
            "sync_id": "0123456789abcdef0123456789abcdef",
            "name": "Hand Built",
            "created_at": 1700000000,
            "cover": null,
            "source": null,
            "source_url": null,
            "rules": [],
            "order": [{ "track": format!("youtube:{YT_D}"), "by_rule": false, "added_at": 1 }],
            "excluded": []
        }]
    })
}

/// S8: a rejected file leaves the database exactly as it was.
#[tokio::test]
async fn a_rejected_file_changes_nothing() {
    let fx = fixture("rejections").await;
    rich_library(&fx).await;
    let before = counts(&fx.pool).await;
    let rows_before = remote_rows(&fx.pool).await;

    let path = fx.base.join("bad.musicapp");
    let attempt = |fx: &Fixture| {
        let pool = fx.pool.clone();
        let covers = fx.covers.clone();
        let path = path.clone();
        async move { import_file(&pool, &covers, &path).await.unwrap_err() }
    };
    let with_manifest = |value: &Value| {
        write_zip(&path, &[("manifest.json", value.to_string().as_bytes())]);
    };

    std::fs::write(&path, b"hello, not a zip").unwrap();
    assert!(attempt(&fx).await.contains("not a music-app export"));

    write_zip(&path, &[("notes.txt", &b"nothing here"[..])]);
    assert!(attempt(&fx).await.contains("not a music-app export"));

    let mut wrong = manifest();
    wrong["format"] = json!("somebody-elses-export");
    with_manifest(&wrong);
    assert!(attempt(&fx).await.contains("not a music-app export"));

    let mut newer = manifest();
    newer["version"] = json!(2);
    newer["something_new"] = json!(true);
    with_manifest(&newer);
    assert!(attempt(&fx).await.contains("newer version"));

    let mut bad_id = manifest();
    bad_id["tracks"][0]["remote_id"] = json!("--exec=evil");
    bad_id["playlists"][0]["order"][0]["track"] = json!("youtube:--exec=evil");
    with_manifest(&bad_id);
    assert!(attempt(&fx).await.contains("damaged"));

    let mut bad_url = manifest();
    bad_url["tracks"][0]["remote_url"] = json!("https://evil.example.com/watch?v=x");
    with_manifest(&bad_url);
    assert!(attempt(&fx).await.contains("damaged"));

    let mut bad_source = manifest();
    bad_source["tracks"][0]["source"] = json!("local");
    with_manifest(&bad_source);
    assert!(attempt(&fx).await.contains("damaged"));

    let mut dangling = manifest();
    dangling["playlists"][0]["order"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "track": format!("youtube:{YT_A}"), "by_rule": false, "added_at": 1 }));
    with_manifest(&dangling);
    assert!(attempt(&fx).await.contains("damaged"));

    let mut dangling_exclusion = manifest();
    dangling_exclusion["playlists"][0]["excluded"] = json!([format!("youtube:{YT_A}")]);
    with_manifest(&dangling_exclusion);
    assert!(attempt(&fx).await.contains("damaged"));

    let mut twice = manifest();
    let copy = twice["playlists"][0].clone();
    twice["playlists"].as_array_mut().unwrap().push(copy);
    with_manifest(&twice);
    assert!(attempt(&fx).await.contains("damaged"));

    let mut missing_cover = manifest();
    missing_cover["playlists"][0]["cover"] = json!("covers/nothing.jpg");
    with_manifest(&missing_cover);
    assert!(attempt(&fx).await.contains("damaged"));

    assert_eq!(counts(&fx.pool).await, before);
    assert_eq!(remote_rows(&fx.pool).await, rows_before);

    // The base the cases above were cut from is itself a good file, so each
    // rejection was for its one defect.
    with_manifest(&manifest());
    let summary = import_file(&fx.pool, &fx.covers, &path).await.unwrap();
    assert_eq!(summary.tracks_added, 1);
    assert_eq!(summary.playlists_created, 1);
}

/// An optional link that is not https is dropped, not fatal: an old row with
/// an `http://` thumbnail must not make a whole library "damaged", and a
/// `file:` one must never reach ffmpeg.
#[tokio::test]
async fn an_unsafe_optional_link_is_dropped_and_the_track_still_lands() {
    let fx = fixture("unsafe-links").await;
    let path = fx.base.join("links.musicapp");

    let mut value = manifest();
    value["tracks"][0]["remote_thumbnail_url"] = json!("http://i.ytimg.com/vi/x/hq.jpg");
    value["tracks"][0]["remote_channel_url"] = json!("file:///etc/passwd");
    value["playlists"][0]["rules"] = json!([{
        "artist_key": "someone",
        "label": "Someone",
        "avatar_url": "file:///etc/passwd",
        "added_at": 1
    }]);
    write_zip(&path, &[("manifest.json", value.to_string().as_bytes())]);

    let summary = import_file(&fx.pool, &fx.covers, &path).await.unwrap();
    assert_eq!(summary.tracks_added, 1);

    let (thumbnail, channel): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT remote_thumbnail_url, remote_channel_url FROM tracks WHERE remote_id = ?",
    )
    .bind(YT_D)
    .fetch_one(&fx.pool)
    .await
    .unwrap();
    assert_eq!((thumbnail, channel), (None, None));

    let avatar: Option<String> =
        sqlx::query_scalar("SELECT avatar_url FROM playlist_artist_rules WHERE artist_key = 'someone'")
            .fetch_one(&fx.pool)
            .await
            .unwrap();
    assert_eq!(avatar, None);
}
