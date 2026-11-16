//! What the frontend is told about when a track arrived and how it is played.
//!
//! The library can already *sort* by date added, last played and play count,
//! so the rows have to be able to *say* the value they were sorted by. Every
//! statement that builds a `Track` names its own columns, so each one is
//! exercised here: a query that forgot the new columns would fail to decode,
//! and one that read the wrong column would carry the wrong number.

use sqlx::SqlitePool;

async fn fixture(name: &str) -> (music_core::db::Db, std::path::PathBuf) {
    let base = std::env::temp_dir().join(format!("music-app-facts-{name}"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let db = music_core::db::init(&base).await.unwrap();
    (db, base)
}

const ADDED: i64 = 1_700_000_000;
const PLAYED: i64 = 1_750_000_000;

/// One local track added long ago and played three times, one never played.
async fn seed(pool: &SqlitePool) -> (i64, i64) {
    let played: i64 = sqlx::query_scalar(
        "INSERT INTO tracks (source, title, artist, local_path, state, duration_secs,
                             date_added, last_played, play_count)
         VALUES ('local', 'Played', 'Someone', 'D:\\music\\played.mp3', 'present', 200,
                 ?, ?, 3) RETURNING id",
    )
    .bind(ADDED)
    .bind(PLAYED)
    .fetch_one(pool)
    .await
    .unwrap();

    let fresh: i64 = sqlx::query_scalar(
        "INSERT INTO tracks (source, title, artist, local_path, state, duration_secs, date_added)
         VALUES ('local', 'Fresh', 'Someone', 'D:\\music\\fresh.mp3', 'present', 100, ?)
         RETURNING id",
    )
    .bind(ADDED + 60)
    .fetch_one(pool)
    .await
    .unwrap();

    (played, fresh)
}

fn assert_facts(tracks: &[music_core::tracks::Track], played: i64, fresh: i64, from: &str) {
    let find = |id: i64| {
        tracks
            .iter()
            .find(|t| t.id == id)
            .unwrap_or_else(|| panic!("{from}: track {id} missing"))
    };

    let p = find(played);
    assert_eq!(p.date_added, ADDED, "{from}: date added");
    assert_eq!(p.last_played, Some(PLAYED), "{from}: last played");
    assert_eq!(p.play_count, 3, "{from}: play count");

    let f = find(fresh);
    assert_eq!(f.date_added, ADDED + 60, "{from}: date added");
    assert_eq!(f.last_played, None, "{from}: never played is None, not 0");
    assert_eq!(f.play_count, 0, "{from}: play count");
}

#[tokio::test]
async fn every_track_list_carries_when_it_was_added_and_played() {
    let (db, base) = fixture("tracks").await;
    let pool = &db.pool;
    let (played, fresh) = seed(pool).await;

    let library = music_core::search::query(pool, None, &[], None, None, None)
        .await
        .unwrap();
    assert_facts(&library, played, fresh, "search::query");

    let listed = music_core::tracks::list_tracks(pool).await.unwrap();
    assert_facts(&listed, played, fresh, "tracks::list_tracks");

    let grouped: Vec<_> = music_core::search::group_by_artist(pool)
        .await
        .unwrap()
        .into_iter()
        .flat_map(|group| group.tracks)
        .collect();
    assert_facts(&grouped, played, fresh, "search::group_by_artist");

    let one = music_core::tracks::track_details(pool, played)
        .await
        .unwrap()
        .into_iter()
        .chain(music_core::tracks::track_details(pool, fresh).await.unwrap())
        .collect::<Vec<_>>();
    assert_facts(&one, played, fresh, "tracks::track_details");

    let recent = music_core::tracks::recently_played(pool, None).await.unwrap();
    assert_eq!(recent.len(), 1, "only the played track is history");
    assert_eq!(recent[0].play_count, 3);
    assert_eq!(recent[0].last_played, Some(PLAYED));

    let playlist: i64 = sqlx::query_scalar("INSERT INTO playlists (name) VALUES ('Mix') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    music_core::playlists::add_tracks(pool, playlist, vec![played, fresh])
        .await
        .unwrap();
    let members =
        music_core::playlists::playlist_tracks(pool, playlist, None, None, None, None, None)
            .await
            .unwrap();
    assert_facts(&members, played, fresh, "playlists::playlist_tracks");

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(base);
}
