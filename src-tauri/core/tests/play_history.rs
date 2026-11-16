//! The per-play log: one row per play, where it came from, read newest first.
//!
//! `history::record` is the statement pair the player runs once a play counts
//! (30 s or the end), so these call it directly rather than through audio:
//! the player's own test (`player_progress.rs`) checks that it gets called.

use music_core::history::{self, PlayKind, PlaySource, PlayedFrom};
use sqlx::SqlitePool;

async fn fixture(name: &str) -> (music_core::db::Db, std::path::PathBuf) {
    let base = std::env::temp_dir().join(format!("music-app-plays-{name}"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let db = music_core::db::init(&base).await.unwrap();
    (db, base)
}

async fn track(pool: &SqlitePool, title: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO tracks (source, title, artist, local_path, state)
         VALUES ('local', ?, 'Someone', ?, 'present') RETURNING id",
    )
    .bind(title)
    .bind(format!("D:\\music\\{title}.mp3"))
    .fetch_one(pool)
    .await
    .unwrap()
}

/// A streamed audition: a row in `tracks`, never kept in the library.
async fn streamed(pool: &SqlitePool, title: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO tracks (source, title, remote_id, remote_url, state, in_library)
         VALUES ('youtube', ?, ?, ?, 'saved', 0) RETURNING id",
    )
    .bind(title)
    .bind(title)
    .bind(format!("https://www.youtube.com/watch?v={title}"))
    .fetch_one(pool)
    .await
    .unwrap()
}

fn from(source: Option<PlaySource>, queued: bool, name: Option<&str>) -> PlayedFrom {
    PlayedFrom::of(source, queued, name)
}

/// The page cursor after `page`: where its last play sits.
fn cursor(page: &[history::Play]) -> (i64, i64) {
    let last = page.last().unwrap();
    (last.played_at, last.id)
}

async fn count(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM plays").fetch_one(pool).await.unwrap()
}

#[tokio::test]
async fn every_play_is_its_own_row_and_the_track_still_counts() {
    let (db, base) = fixture("rows").await;
    let pool = &db.pool;
    let song = track(pool, "Song").await;
    let library = from(Some(PlaySource::Library), false, Some("your library"));

    history::record(pool, song, &library).await.unwrap();
    history::record(pool, song, &library).await.unwrap();

    assert_eq!(count(pool).await, 2, "two plays of one track are two rows");

    let (plays, last): (i64, Option<i64>) =
        sqlx::query_as("SELECT play_count, last_played FROM tracks WHERE id = ?")
            .bind(song)
            .fetch_one(pool)
            .await
            .unwrap();
    assert_eq!(plays, 2, "play_count keeps counting");
    let newest: i64 = sqlx::query_scalar("SELECT MAX(played_at) FROM plays")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(last, Some(newest), "last_played is the newest play's time");

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(base);
}

#[tokio::test]
async fn each_play_says_where_it_came_from() {
    let (db, base) = fixture("sources").await;
    let pool = &db.pool;
    let song = track(pool, "Song").await;
    let heard = streamed(pool, "abc").await;
    let mix: i64 = sqlx::query_scalar("INSERT INTO playlists (name) VALUES ('Mix') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();

    let cases = [
        (song, from(Some(PlaySource::Library), false, Some("your library"))),
        (song, from(Some(PlaySource::Playlist { id: mix }), false, Some("Mix"))),
        (heard, from(Some(PlaySource::Search), false, Some("YouTube search"))),
        (heard, from(Some(PlaySource::Radio), false, Some("Radio · Song"))),
        // Queued by hand: the context it sits in says nothing about it.
        (song, from(Some(PlaySource::Playlist { id: mix }), true, Some("Mix"))),
        (song, from(None, false, Some("recently played"))),
    ];
    for (id, played) in &cases {
        history::record(pool, *id, played).await.unwrap();
    }

    let page = history::plays(pool, 50, None, None, None).await.unwrap();
    let seen: Vec<_> = page
        .iter()
        .rev()
        .map(|p| (p.track.id, p.source, p.playlist_id, p.context_name.clone()))
        .collect();
    assert_eq!(
        seen,
        vec![
            (song, PlayKind::Library, None, Some("your library".into())),
            (song, PlayKind::Playlist, Some(mix), Some("Mix".into())),
            (heard, PlayKind::Search, None, Some("YouTube search".into())),
            (heard, PlayKind::Radio, None, Some("Radio · Song".into())),
            (song, PlayKind::Queue, None, None),
            (song, PlayKind::Unknown, None, Some("recently played".into())),
        ]
    );
    // A streamed track nobody kept is in the log all the same.
    assert!(page.iter().any(|p| p.track.id == heard && !p.track.in_library));

    let searched = history::plays(pool, 50, None, Some(PlayKind::Search), None).await.unwrap();
    assert_eq!(searched.len(), 1, "the filter keeps search plays only");
    assert_eq!(searched[0].source, PlayKind::Search);

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(base);
}

/// A playlist id the caller still holds after the playlist was deleted must
/// not cost the play: it is logged without the link.
#[tokio::test]
async fn a_play_naming_a_missing_playlist_is_kept_without_the_link() {
    let (db, base) = fixture("missing-playlist").await;
    let pool = &db.pool;
    let song = track(pool, "Song").await;

    history::record(pool, song, &from(Some(PlaySource::Playlist { id: 999 }), false, Some("Gone")))
        .await
        .unwrap();

    let page = history::plays(pool, 50, None, None, None).await.unwrap();
    assert_eq!(page.len(), 1);
    assert_eq!(page[0].source, PlayKind::Playlist);
    assert_eq!(page[0].playlist_id, None);

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(base);
}

#[tokio::test]
async fn deleting_a_playlist_keeps_its_plays_and_deleting_a_track_drops_them() {
    let (db, base) = fixture("deletes").await;
    let pool = &db.pool;
    let song = track(pool, "Song").await;
    let other = track(pool, "Other").await;
    let mix = music_core::playlists::create_playlist(pool, "Mix".into()).await.unwrap().id;

    let played = from(Some(PlaySource::Playlist { id: mix }), false, Some("Mix"));
    history::record(pool, song, &played).await.unwrap();
    history::record(pool, other, &played).await.unwrap();

    music_core::playlists::delete_playlist(pool, mix).await.unwrap();
    let page = history::plays(pool, 50, None, None, None).await.unwrap();
    assert_eq!(page.len(), 2, "a deleted playlist's plays stay");
    assert!(page.iter().all(|p| p.playlist_id.is_none()), "their link goes");
    assert!(page.iter().all(|p| p.source == PlayKind::Playlist));
    assert!(page.iter().all(|p| p.context_name.as_deref() == Some("Mix")));

    // The app never deletes a track row today; a future one that does
    // takes its plays with it.
    sqlx::query("DELETE FROM tracks WHERE id = ?").bind(song).execute(pool).await.unwrap();
    let page = history::plays(pool, 50, None, None, None).await.unwrap();
    assert_eq!(page.len(), 1);
    assert_eq!(page[0].track.id, other);

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(base);
}

#[tokio::test]
async fn pages_read_newest_first_and_continue_after_the_last_row() {
    let (db, base) = fixture("pages").await;
    let pool = &db.pool;
    let song = track(pool, "Song").await;
    let played = from(Some(PlaySource::Library), false, None);
    for _ in 0..5 {
        history::record(pool, song, &played).await.unwrap();
    }
    // Spread over time, the oldest written last: the order is by when, not
    // by id.
    sqlx::raw_sql(
        "UPDATE plays SET played_at = 1000 + id * 10 WHERE id < 5;
         UPDATE plays SET played_at = 500 WHERE id = 5;",
    )
    .execute(pool)
    .await
    .unwrap();

    let first = history::plays(pool, 2, None, None, None).await.unwrap();
    let ids: Vec<i64> = first.iter().map(|p| p.id).collect();
    assert_eq!(ids, vec![4, 3]);

    let second = history::plays(pool, 2, Some(cursor(&first)), None, None).await.unwrap();
    let ids: Vec<i64> = second.iter().map(|p| p.id).collect();
    assert_eq!(ids, vec![2, 1]);

    let last = history::plays(pool, 2, Some(cursor(&second)), None, None).await.unwrap();
    let ids: Vec<i64> = last.iter().map(|p| p.id).collect();
    assert_eq!(ids, vec![5], "the oldest play comes last though written last");
    assert!(history::plays(pool, 2, Some(cursor(&last)), None, None).await.unwrap().is_empty());

    // Two plays in one second: the newer id first.
    sqlx::query("UPDATE plays SET played_at = 2000 WHERE id IN (1, 2)")
        .execute(pool)
        .await
        .unwrap();
    let top = history::plays(pool, 2, None, None, None).await.unwrap();
    let ids: Vec<i64> = top.iter().map(|p| p.id).collect();
    assert_eq!(ids, vec![2, 1]);

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(base);
}

/// The cursor is where the last row shown sat, not the row itself: a row gone
/// since the page was read (its track deleted, the cascade taking its plays)
/// must not end the history early.
#[tokio::test]
async fn a_page_continues_after_its_cursor_row_is_gone() {
    let (db, base) = fixture("gone-cursor").await;
    let pool = &db.pool;
    let played = from(Some(PlaySource::Library), false, None);
    for title in ["One", "Two", "Three", "Four"] {
        let song = track(pool, title).await;
        history::record(pool, song, &played).await.unwrap();
    }
    sqlx::query("UPDATE plays SET played_at = 1000 + id * 10").execute(pool).await.unwrap();

    let first = history::plays(pool, 2, None, None, None).await.unwrap();
    let titles: Vec<&str> = first.iter().map(|p| p.track.title.as_str()).collect();
    assert_eq!(titles, vec!["Four", "Three"]);
    let gone = first.last().unwrap().track.id;

    sqlx::query("DELETE FROM tracks WHERE id = ?").bind(gone).execute(pool).await.unwrap();

    let next = history::plays(pool, 2, Some(cursor(&first)), None, None).await.unwrap();
    let titles: Vec<&str> = next.iter().map(|p| p.track.title.as_str()).collect();
    assert_eq!(titles, vec!["Two", "One"], "the next page is still there");

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(base);
}

#[tokio::test]
async fn the_log_can_be_searched_by_title_or_artist() {
    let (db, base) = fixture("matching").await;
    let pool = &db.pool;
    let song = track(pool, "Blue Song").await;
    let other = track(pool, "Red 100%").await;
    let played = from(None, false, None);
    history::record(pool, song, &played).await.unwrap();
    history::record(pool, other, &played).await.unwrap();

    let titles = |page: Vec<history::Play>| -> Vec<String> {
        page.into_iter().map(|p| p.track.title).collect()
    };
    assert_eq!(titles(history::plays(pool, 50, None, None, Some("blue")).await.unwrap()), vec!["Blue Song"]);
    assert_eq!(history::plays(pool, 50, None, None, Some("someone")).await.unwrap().len(), 2);
    // `%` is a character to find, not a wildcard.
    assert_eq!(titles(history::plays(pool, 50, None, None, Some("0%")).await.unwrap()), vec!["Red 100%"]);
    assert_eq!(history::plays(pool, 50, None, None, Some("  ")).await.unwrap().len(), 2, "blank is no filter");

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(base);
}

#[tokio::test]
async fn clearing_empties_the_log_and_keeps_the_counts() {
    let (db, base) = fixture("clear").await;
    let pool = &db.pool;
    let song = track(pool, "Song").await;
    let played = from(Some(PlaySource::Library), false, None);
    history::record(pool, song, &played).await.unwrap();
    history::record(pool, song, &played).await.unwrap();
    let before: Vec<i64> = sqlx::query_scalar("SELECT id FROM plays").fetch_all(pool).await.unwrap();

    assert_eq!(history::clear(pool).await.unwrap(), 2);
    assert_eq!(count(pool).await, 0);

    let (plays, last): (i64, Option<i64>) =
        sqlx::query_as("SELECT play_count, last_played FROM tracks WHERE id = ?")
            .bind(song)
            .fetch_one(pool)
            .await
            .unwrap();
    assert_eq!(plays, 2, "play counts are stats, not history");
    assert!(last.is_some());

    // An id is never handed out twice, so a page cursor from before the
    // clear cannot land in newer plays.
    history::record(pool, song, &played).await.unwrap();
    let after: i64 = sqlx::query_scalar("SELECT id FROM plays").fetch_one(pool).await.unwrap();
    assert!(before.iter().all(|&id| after > id));

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(base);
}
