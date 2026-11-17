use std::path::Path;
use std::time::Duration;

use sqlx::sqlite::{
    SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous,
};
use sqlx::SqlitePool;

/// Managed Tauri state. Commands take this as `State<'_, Db>`.
pub struct Db {
    pub pool: SqlitePool,
}

/// Opens (creating if needed) the library database and runs pending migrations.
///
/// The PRAGMAs live on `SqliteConnectOptions` rather than being executed after
/// the pool is built, because sqlx applies connect options to *every* connection
/// the pool opens. `foreign_keys` is per-connection and defaults to OFF, so
/// running it once against the pool would leave the other connections without
/// constraint enforcement.
pub async fn init(app_data_dir: &Path) -> Result<Db, Box<dyn std::error::Error>> {
    // `create_if_missing` creates the database file, not its parent directory,
    // and app_data_dir does not exist yet on a fresh install.
    std::fs::create_dir_all(app_data_dir)?;

    let options = SqliteConnectOptions::new()
        .filename(app_data_dir.join("library.db"))
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true)
        // SQLite serializes writers; wait rather than erroring with SQLITE_BUSY.
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    let migrator = sqlx::migrate!("./migrations");
    accept_line_ending_checksums(&pool, &migrator).await?;
    migrator.run(&pool).await?;

    Ok(Db { pool })
}

/// Updates the recorded checksum of any applied migration whose SQL differs
/// from the built-in copy only in its line endings.
///
/// sqlx checksums each migration file byte for byte and refuses to open a
/// library whose applied migrations no longer match. Git on Windows rewrites
/// line endings on checkout (`core.autocrlf`), so which bytes a build carried
/// -- and so which checksum a library recorded -- depended on the checkout,
/// file by file: one real library had migration 24 recorded from a CRLF copy
/// and the rest from LF ones, and a build with the SQL unchanged locked it out.
///
/// Only a recorded checksum that equals the built-in SQL with LF or with CRLF
/// line endings is updated. Anything else is a migration that really changed,
/// and is left for `run` to refuse exactly as before.
async fn accept_line_ending_checksums(
    pool: &SqlitePool,
    migrator: &sqlx::migrate::Migrator,
) -> Result<(), sqlx::Error> {
    use sha2::{Digest, Sha384};

    let tracked: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master
                        WHERE type = 'table' AND name = '_sqlx_migrations')",
    )
    .fetch_one(pool)
    .await?;
    if !tracked {
        return Ok(());
    }

    let applied: Vec<(i64, Vec<u8>)> =
        sqlx::query_as("SELECT version, checksum FROM _sqlx_migrations")
            .fetch_all(pool)
            .await?;

    for (version, recorded) in applied {
        let Some(migration) = migrator
            .iter()
            .find(|m| m.version == version && !m.migration_type.is_down_migration())
        else {
            continue;
        };
        if *migration.checksum == *recorded {
            continue;
        }

        let lf = migration.sql.as_str().replace("\r\n", "\n");
        let crlf = lf.replace('\n', "\r\n");
        let same_sql = [lf, crlf]
            .iter()
            .any(|variant| Sha384::digest(variant).as_slice() == recorded.as_slice());

        if same_sql {
            sqlx::query("UPDATE _sqlx_migrations SET checksum = ? WHERE version = ?")
                .bind(migration.checksum.as_ref())
                .bind(version)
                .execute(pool)
                .await?;
        }
    }

    Ok(())
}

/// Writes a consistent copy of the library at `source` to a new file at
/// `target`, without changing the source.
///
/// `VACUUM INTO` over a read-only connection rather than copying files: the
/// library runs in WAL mode, so while another process has it open the newest
/// rows live in `library.db-wal`, and a copy of the bare file -- or of the
/// three files at slightly different moments -- can be stale or corrupt.
/// Fails rather than overwrite when `target` already exists.
///
/// Writes nothing next to the source when nothing has it open: even a
/// read-only connection to a WAL database creates its `-wal` and `-shm`
/// files, so a source with no `-wal` -- every change already in the main
/// file -- is opened as immutable instead, which reads it without them.
pub async fn snapshot_into(source: &Path, target: &Path) -> Result<(), String> {
    if target.exists() {
        return Err(format!("{} already exists", target.display()));
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let mut wal = source.as_os_str().to_owned();
    wal.push("-wal");
    let in_use = Path::new(&wal).exists();

    let options = SqliteConnectOptions::new()
        .filename(source)
        .read_only(true)
        .immutable(!in_use)
        .busy_timeout(Duration::from_secs(5));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .map_err(|e| format!("could not open {}: {e}", source.display()))?;

    let target = target.to_str().ok_or("the target path is not valid UTF-8")?;
    sqlx::query("VACUUM INTO ?")
        .bind(target)
        .execute(&pool)
        .await
        .map_err(|e| format!("could not copy the library: {e}"))?;
    pool.close().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("music-app-db-snapshot-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The case that matters: the installed app is open, so the newest rows
    /// are still in its write-ahead log and not yet in `library.db` itself. A
    /// copy of the bare file would miss them; the snapshot must not.
    #[tokio::test]
    async fn a_snapshot_of_a_library_in_use_holds_everything_written_to_it() {
        let source = fresh_dir("source");
        let live = init(&source).await.unwrap();
        sqlx::query("INSERT INTO tracks (source, title, local_path, state) VALUES ('local', 'Kept', 'Z:/kept.flac', 'present')")
            .execute(&live.pool)
            .await
            .unwrap();

        let target = fresh_dir("target").join("library.db");
        snapshot_into(&source.join("library.db"), &target).await.unwrap();

        let copy = SqlitePoolOptions::new()
            .connect_with(SqliteConnectOptions::new().filename(&target))
            .await
            .unwrap();
        let titles: Vec<String> = sqlx::query_scalar("SELECT title FROM tracks")
            .fetch_all(&copy)
            .await
            .unwrap();
        assert_eq!(titles, vec!["Kept"]);

        // The original is still open, writable and unchanged by being read.
        sqlx::query("INSERT INTO tracks (source, title, local_path, state) VALUES ('local', 'After', 'Z:/after.flac', 'present')")
            .execute(&live.pool)
            .await
            .unwrap();
        let in_source: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tracks")
            .fetch_one(&live.pool)
            .await
            .unwrap();
        assert_eq!(in_source, 2);
    }

    #[tokio::test]
    async fn a_snapshot_never_overwrites_an_existing_library() {
        let source = fresh_dir("no-overwrite-source");
        init(&source).await.unwrap();
        let target_dir = fresh_dir("no-overwrite-target");
        std::fs::write(target_dir.join("library.db"), b"already here").unwrap();

        assert!(snapshot_into(&source.join("library.db"), &target_dir.join("library.db")).await.is_err());
        assert_eq!(std::fs::read(target_dir.join("library.db")).unwrap(), b"already here");
    }

    /// The migrations against a *real* library, not an empty one.
    ///
    /// A fresh database proves the statements parse; it does not prove they
    /// survive nine hundred remote rows, a populated FTS index and whatever
    /// the last twenty-four migrations left behind. Points at a copy named by
    /// the environment, so it runs where there is a library to run it against
    /// and is skipped everywhere else.
    #[tokio::test]
    #[ignore = "needs a copy of a real library at MUSIC_APP_TEST_DB"]
    async fn migrations_apply_to_a_real_library() {
        let Ok(dir) = std::env::var("MUSIC_APP_TEST_DB") else {
            eprintln!("skipped: set MUSIC_APP_TEST_DB to a directory holding library.db");
            return;
        };
        let dir = std::path::PathBuf::from(dir);

        let before: i64 = {
            let db = init(&dir).await.expect("the copy should open");
            sqlx::query_scalar("SELECT COUNT(*) FROM tracks")
                .fetch_one(&db.pool)
                .await
                .unwrap()
        };

        // Applied, and the column is really there and writable.
        let db = init(&dir).await.expect("re-running migrations should be a no-op");
        let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tracks")
            .fetch_one(&db.pool)
            .await
            .unwrap();
        assert_eq!(before, after, "a migration lost rows");

        let missing: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM tracks WHERE source != 'local' AND remote_channel_url IS NULL",
        )
        .fetch_one(&db.pool)
        .await
        .unwrap();
        eprintln!("{after} tracks; {missing} remote rows still without an artist page");
    }

    /// Guards against a malformed or conflicting migration reaching a release.
    #[tokio::test]
    async fn migrations_apply_to_a_fresh_database() {
        let dir = std::env::temp_dir().join(format!("music-app-test-{}", std::process::id()));
        let db = init(&dir).await.expect("migrations should apply cleanly");

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM library_folders")
            .fetch_one(&db.pool)
            .await
            .expect("library_folders should exist");

        assert_eq!(count, 0);

        db.pool.close().await;
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The upgrade path for a database that already has tracks in it.
    ///
    /// The fresh-database test above cannot catch any of what follows: 0007
    /// rebuilds `tracks`, and a rebuild is where rows get dropped, `remote_url`
    /// fails to backfill, or -- the failure 0006 warns about in capitals -- the
    /// FTS index is left orphaned and searches quietly return nothing.
    ///
    /// Applies the migration SQL directly rather than through sqlx's migrator,
    /// because the risk being tested is in the SQL, and the migrator's own
    /// bookkeeping is already covered above.
    #[tokio::test]
    async fn upgrading_a_populated_database_keeps_its_tracks_and_its_search() {
        // One connection: an in-memory database is per-connection, so a pool
        // would hand each query its own empty database.
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory database");

        // --- the world as it was before this migration ---
        for file in [
            "0001_library_folders.sql",
            "0002_tracks.sql",
            "0003_track_state_constraints.sql",
            "0004_playlists.sql",
            "0005_tags.sql",
            "0006_track_search.sql",
        ] {
            let sql = std::fs::read_to_string(format!("./migrations/{file}"))
                .unwrap_or_else(|e| panic!("reading {file}: {e}"));
            // Read from disk, so not a `&'static str`. These are the project's
            // own migration files, not anything user-supplied.
            sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                .execute(&pool)
                .await
                .unwrap_or_else(|e| panic!("applying {file}: {e}"));
        }

        sqlx::raw_sql(
            "INSERT INTO tracks (source, title, artist, local_path, state)
             VALUES ('local', 'Paranoid Android', 'Radiohead', 'D:/music/pa.mp3', 'present');
             INSERT INTO tracks (source, title, state, yt_video_id, yt_channel)
             VALUES ('youtube', 'Never Gonna Give You Up', 'saved',
                     'dQw4w9WgXcQ', 'Rick Astley');",
        )
        .execute(&pool)
        .await
        .expect("seeding pre-migration rows");

        // --- the migration under test ---
        let sql = std::fs::read_to_string("./migrations/0007_multi_source_tracks.sql").unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&pool)
            .await
            .expect("0007 should apply to a populated database");

        // Nothing lost in the rebuild.
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tracks")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count, 2, "the rebuild dropped rows");

        // A YouTube URL *is* derivable from its id, which is what makes the
        // backfill possible at all -- and precisely the assumption that stops
        // holding for SoundCloud.
        let (remote_id, remote_url): (String, String) = sqlx::query_as(
            "SELECT remote_id, remote_url FROM tracks WHERE source = 'youtube'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(remote_id, "dQw4w9WgXcQ");
        assert_eq!(remote_url, "https://www.youtube.com/watch?v=dQw4w9WgXcQ");

        // Local rows keep NULL remote columns and their path.
        let local_path: String =
            sqlx::query_scalar("SELECT local_path FROM tracks WHERE source = 'local'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(local_path, "D:/music/pa.mp3");

        // --- the silent failure 0006 warns about ---
        let hits: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM tracks_fts WHERE tracks_fts MATCH 'paranoid'",
        )
        .fetch_one(&pool)
        .await
        .expect("tracks_fts must still exist and be queryable");
        assert_eq!(hits, 1, "the FTS index was not backfilled after the rebuild");

        // And the triggers came back, not just the table.
        sqlx::raw_sql(
            "INSERT INTO tracks (source, title, local_path, state)
             VALUES ('local', 'Weird Fishes', 'D:/music/wf.mp3', 'present');",
        )
        .execute(&pool)
        .await
        .unwrap();

        let hits: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM tracks_fts WHERE tracks_fts MATCH 'fishes'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(hits, 1, "the AFTER INSERT trigger was not recreated");

        pool.close().await;
    }

    /// The point of `UNIQUE (source, remote_id)` rather than a global unique
    /// column: SoundCloud ids are plain integers, so one provider's id must not
    /// be able to block another's forever.
    #[tokio::test]
    async fn the_same_remote_id_is_allowed_on_two_different_providers() {
        let dir = std::env::temp_dir().join(format!("music-app-ids-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let db = init(&dir).await.expect("migrations apply");

        sqlx::raw_sql(
            "INSERT INTO tracks (source, title, state, remote_id, remote_url)
             VALUES ('soundcloud', 'One More Time', 'saved', '199428706',
                     'https://soundcloud.com/daft-punk-id/one-more-time');",
        )
        .execute(&db.pool)
        .await
        .expect("a SoundCloud track inserts");

        // Same id, different provider.
        sqlx::raw_sql(
            "INSERT INTO tracks (source, title, state, remote_id, remote_url)
             VALUES ('youtube', 'Something Else', 'saved', '199428706',
                     'https://www.youtube.com/watch?v=dQw4w9WgXcQ');",
        )
        .execute(&db.pool)
        .await
        .expect("the same id on another provider must not collide");

        // Same id *and* provider still collides, which is what makes saving
        // idempotent.
        let duplicate = sqlx::raw_sql(
            "INSERT INTO tracks (source, title, state, remote_id, remote_url)
             VALUES ('soundcloud', 'Duplicate', 'saved', '199428706',
                     'https://soundcloud.com/daft-punk-id/one-more-time');",
        )
        .execute(&db.pool)
        .await;
        assert!(duplicate.is_err(), "a provider's own ids must stay unique");

        db.pool.close().await;
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A remote row with no URL is unplayable, so the schema refuses it rather
    /// than letting it fail later at resolve time.
    #[tokio::test]
    async fn a_remote_track_without_a_url_is_rejected() {
        let dir = std::env::temp_dir().join(format!("music-app-nourl-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let db = init(&dir).await.expect("migrations apply");

        let result = sqlx::raw_sql(
            "INSERT INTO tracks (source, title, state, remote_id)
             VALUES ('soundcloud', 'No URL', 'saved', '199428706');",
        )
        .execute(&db.pool)
        .await;

        assert!(result.is_err(), "remote rows must carry a URL");

        db.pool.close().await;
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Every playlist gets a `sync_id`, the identity an export carries between
    /// devices: the rows already there when 0028 runs, and every row inserted
    /// afterwards by any path, without that path having to know about it.
    #[tokio::test]
    async fn every_playlist_gets_a_distinct_sync_id_before_and_after_0028() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory database");

        let mut earlier: Vec<String> = std::fs::read_dir("./migrations")
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .filter(|name| name.as_str() < "0028")
            .collect();
        earlier.sort();
        for file in earlier {
            let sql = std::fs::read_to_string(format!("./migrations/{file}")).unwrap();
            sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                .execute(&pool)
                .await
                .unwrap_or_else(|e| panic!("applying {file}: {e}"));
        }

        sqlx::raw_sql("INSERT INTO playlists (name) VALUES ('Chill'), ('Chill');")
            .execute(&pool)
            .await
            .unwrap();

        let sql = std::fs::read_to_string("./migrations/0028_playlist_sync_id.sql").unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&pool)
            .await
            .expect("0028 should apply to a populated database");

        sqlx::query("INSERT INTO playlists (name) VALUES ('After')")
            .execute(&pool)
            .await
            .unwrap();

        let ids: Vec<Option<String>> =
            sqlx::query_scalar("SELECT sync_id FROM playlists ORDER BY id")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(ids.len(), 3);
        for id in &ids {
            let id = id.as_deref().expect("a playlist was left without a sync_id");
            assert_eq!(id.len(), 32, "{id}");
            assert!(id.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()), "{id}");
        }
        let distinct: std::collections::HashSet<_> = ids.iter().collect();
        assert_eq!(distinct.len(), 3, "two playlists share a sync_id: {ids:?}");

        // An id given explicitly is kept, which is what import relies on.
        sqlx::query("INSERT INTO playlists (name, sync_id) VALUES ('Given', 'abc')")
            .execute(&pool)
            .await
            .unwrap();
        let kept: String = sqlx::query_scalar("SELECT sync_id FROM playlists WHERE name = 'Given'")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(kept, "abc");

        let duplicate = sqlx::query("INSERT INTO playlists (name, sync_id) VALUES ('Twin', 'abc')")
            .execute(&pool)
            .await;
        assert!(duplicate.is_err(), "a sync_id must identify one playlist");
    }

    /// 0029 on a library that already has playlists: every one starts
    /// unpinned, and nothing else about it changes.
    #[tokio::test]
    async fn existing_playlists_start_unpinned_and_intact_after_0029() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory database");

        let mut earlier: Vec<String> = std::fs::read_dir("./migrations")
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .filter(|name| name.as_str() < "0029")
            .collect();
        earlier.sort();
        for file in earlier {
            let sql = std::fs::read_to_string(format!("./migrations/{file}")).unwrap();
            sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                .execute(&pool)
                .await
                .unwrap_or_else(|e| panic!("applying {file}: {e}"));
        }

        sqlx::raw_sql(
            "INSERT INTO playlists (name, cover_key, created_at, source, source_url, last_played, play_count)
             VALUES ('Chill', 'k1', 100, NULL, NULL, 500, 3),
                    ('Imported', NULL, 200, 'youtube', 'https://www.youtube.com/playlist?list=x', NULL, 0);
             INSERT INTO tracks (source, title, local_path, state)
             VALUES ('local', 'Kept', 'D:/music/kept.mp3', 'present');
             INSERT INTO playlist_tracks (playlist_id, track_id, position) VALUES (1, 1, 0);",
        )
        .execute(&pool)
        .await
        .expect("seeding pre-migration rows");

        type Row = (i64, String, Option<String>, i64, Option<String>, Option<String>, Option<i64>, i64, String);
        let read = "SELECT id, name, cover_key, created_at, source, source_url, last_played, play_count, sync_id
                    FROM playlists ORDER BY id";
        let before: Vec<Row> = sqlx::query_as(read).fetch_all(&pool).await.unwrap();

        let sql = std::fs::read_to_string("./migrations/0029_playlist_pins.sql").unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&pool)
            .await
            .expect("0029 should apply to a populated database");

        let after: Vec<Row> = sqlx::query_as(read).fetch_all(&pool).await.unwrap();
        assert_eq!(before, after, "0029 changed an existing playlist");

        let pins: Vec<Option<i64>> =
            sqlx::query_scalar("SELECT pin_position FROM playlists ORDER BY id")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(pins, vec![None, None], "an existing playlist came out pinned");

        let members: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM playlist_tracks")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(members, 1, "0029 touched a playlist's tracks");

        // A playlist made afterwards, by an insert that knows nothing of pins,
        // is unpinned too.
        sqlx::query("INSERT INTO playlists (name) VALUES ('After')")
            .execute(&pool)
            .await
            .unwrap();
        let new_pin: Option<i64> =
            sqlx::query_scalar("SELECT pin_position FROM playlists WHERE name = 'After'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(new_pin, None);
    }

    /// 0030 on a library that already has playlists: none gains a
    /// description, and nothing else about it changes, its pin included.
    #[tokio::test]
    async fn existing_playlists_have_no_description_and_stay_intact_after_0030() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory database");

        let mut earlier: Vec<String> = std::fs::read_dir("./migrations")
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .filter(|name| name.as_str() < "0030")
            .collect();
        earlier.sort();
        for file in earlier {
            let sql = std::fs::read_to_string(format!("./migrations/{file}")).unwrap();
            sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                .execute(&pool)
                .await
                .unwrap_or_else(|e| panic!("applying {file}: {e}"));
        }

        sqlx::raw_sql(
            "INSERT INTO playlists (name, cover_key, created_at, source, source_url, last_played, play_count, pin_position)
             VALUES ('Chill', 'k1', 100, NULL, NULL, 500, 3, 0),
                    ('Imported', NULL, 200, 'youtube', 'https://www.youtube.com/playlist?list=x', NULL, 0, NULL);
             INSERT INTO tracks (source, title, local_path, state)
             VALUES ('local', 'Kept', 'D:/music/kept.mp3', 'present');
             INSERT INTO playlist_tracks (playlist_id, track_id, position) VALUES (1, 1, 0);",
        )
        .execute(&pool)
        .await
        .expect("seeding pre-migration rows");

        type Row = (
            i64,
            String,
            Option<String>,
            i64,
            Option<String>,
            Option<String>,
            Option<i64>,
            i64,
            String,
            Option<i64>,
        );
        let read = "SELECT id, name, cover_key, created_at, source, source_url, last_played, play_count, sync_id,
                           pin_position
                    FROM playlists ORDER BY id";
        let before: Vec<Row> = sqlx::query_as(read).fetch_all(&pool).await.unwrap();

        let sql = std::fs::read_to_string("./migrations/0030_playlist_descriptions.sql").unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&pool)
            .await
            .expect("0030 should apply to a populated database");

        let after: Vec<Row> = sqlx::query_as(read).fetch_all(&pool).await.unwrap();
        assert_eq!(before, after, "0030 changed an existing playlist");

        let descriptions: Vec<Option<String>> =
            sqlx::query_scalar("SELECT description FROM playlists ORDER BY id")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(descriptions, vec![None, None], "an existing playlist came out described");

        let members: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM playlist_tracks")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(members, 1, "0030 touched a playlist's tracks");

        // A playlist made afterwards, by an insert that knows nothing of
        // descriptions, has none either.
        sqlx::query("INSERT INTO playlists (name) VALUES ('After')")
            .execute(&pool)
            .await
            .unwrap();
        let new_description: Option<String> =
            sqlx::query_scalar("SELECT description FROM playlists WHERE name = 'After'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(new_description, None);
    }

    /// 0031 on a library that already has tracks, plays and playlists: the
    /// log starts empty (nothing is made up from `last_played`), and no
    /// track or playlist changes.
    #[tokio::test]
    async fn the_play_log_starts_empty_and_nothing_else_changes_after_0031() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                "sqlite::memory:"
                    .parse::<sqlx::sqlite::SqliteConnectOptions>()
                    .unwrap()
                    .foreign_keys(true),
            )
            .await
            .expect("in-memory database");

        let mut earlier: Vec<String> = std::fs::read_dir("./migrations")
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .filter(|name| name.as_str() < "0031")
            .collect();
        earlier.sort();
        for file in earlier {
            let sql = std::fs::read_to_string(format!("./migrations/{file}")).unwrap();
            sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                .execute(&pool)
                .await
                .unwrap_or_else(|e| panic!("applying {file}: {e}"));
        }

        sqlx::raw_sql(
            "INSERT INTO playlists (name, cover_key, created_at, last_played, play_count, pin_position, description)
             VALUES ('Chill', 'k1', 100, 500, 3, 0, 'Evenings');
             INSERT INTO tracks (source, title, local_path, state, date_added, last_played, play_count)
             VALUES ('local', 'Played', 'D:/music/played.mp3', 'present', 50, 900, 4),
                    ('local', 'Fresh', 'D:/music/fresh.mp3', 'present', 60, NULL, 0);
             INSERT INTO playlist_tracks (playlist_id, track_id, position) VALUES (1, 1, 0);",
        )
        .execute(&pool)
        .await
        .expect("seeding pre-migration rows");

        type TrackRow = (i64, String, i64, Option<i64>, i64, bool);
        let tracks = "SELECT id, title, date_added, last_played, play_count, in_library
                      FROM tracks ORDER BY id";
        type PlaylistRow = (i64, String, Option<i64>, i64, Option<i64>, Option<String>);
        let playlists = "SELECT id, name, last_played, play_count, pin_position, description
                         FROM playlists ORDER BY id";
        let tracks_before: Vec<TrackRow> = sqlx::query_as(tracks).fetch_all(&pool).await.unwrap();
        let playlists_before: Vec<PlaylistRow> =
            sqlx::query_as(playlists).fetch_all(&pool).await.unwrap();

        let sql = std::fs::read_to_string("./migrations/0031_play_history.sql").unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&pool)
            .await
            .expect("0031 should apply to a populated database");

        let tracks_after: Vec<TrackRow> = sqlx::query_as(tracks).fetch_all(&pool).await.unwrap();
        let playlists_after: Vec<PlaylistRow> =
            sqlx::query_as(playlists).fetch_all(&pool).await.unwrap();
        assert_eq!(tracks_before, tracks_after, "0031 changed a track");
        assert_eq!(playlists_before, playlists_after, "0031 changed a playlist");

        let plays: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM plays")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(plays, 0, "the log starts empty: no play is invented");

        let members: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM playlist_tracks")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(members, 1, "0031 touched a playlist's tracks");

        // The table's own rules: a known source only, and a playlist link
        // only on a playlist play.
        let bad_source = sqlx::query(
            "INSERT INTO plays (track_id, played_at, source) VALUES (1, 1000, 'liked')",
        )
        .execute(&pool)
        .await;
        assert!(bad_source.is_err(), "an unknown source must be refused");
        let stray_link = sqlx::query(
            "INSERT INTO plays (track_id, played_at, source, playlist_id) VALUES (1, 1000, 'search', 1)",
        )
        .execute(&pool)
        .await;
        assert!(stray_link.is_err(), "a playlist link outside a playlist play must be refused");
        let missing_track = sqlx::query(
            "INSERT INTO plays (track_id, played_at, source) VALUES (99, 1000, 'library')",
        )
        .execute(&pool)
        .await;
        assert!(missing_track.is_err(), "a play must name a real track");
        sqlx::query(
            "INSERT INTO plays (track_id, played_at, source, playlist_id, context_name)
             VALUES (1, 1000, 'playlist', 1, 'Chill')",
        )
        .execute(&pool)
        .await
        .expect("a well-formed play");
    }

    /// 0032 on a library that already has a saved curve, tags and playlists:
    /// the presets start empty, and the current curve and everything else
    /// stay as they were.
    #[tokio::test]
    async fn the_eq_presets_start_empty_and_nothing_else_changes_after_0032() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                "sqlite::memory:"
                    .parse::<sqlx::sqlite::SqliteConnectOptions>()
                    .unwrap()
                    .foreign_keys(true),
            )
            .await
            .expect("in-memory database");

        let mut earlier: Vec<String> = std::fs::read_dir("./migrations")
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .filter(|name| name.as_str() < "0032")
            .collect();
        earlier.sort();
        for file in earlier {
            let sql = std::fs::read_to_string(format!("./migrations/{file}")).unwrap();
            sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                .execute(&pool)
                .await
                .unwrap_or_else(|e| panic!("applying {file}: {e}"));
        }

        sqlx::raw_sql(
            "INSERT INTO settings (key, value)
             VALUES ('equalizerGains', '[6.0,5.0,4.0,2.0,0.0,0.0,0.0,0.0,0.0,0.5]'),
                    ('equalizerEnabled', 'true');
             INSERT INTO tags (name, name_key) VALUES ('Rock', 'rock');
             INSERT INTO playlists (name, pin_position, description) VALUES ('Chill', 0, 'Evenings');",
        )
        .execute(&pool)
        .await
        .expect("seeding pre-migration rows");

        let settings = "SELECT key, value FROM settings ORDER BY key";
        let tags = "SELECT id, name, name_key FROM tags ORDER BY id";
        let playlists = "SELECT id, name, pin_position, description FROM playlists ORDER BY id";
        type PlaylistRow = (i64, String, Option<i64>, Option<String>);
        let settings_before: Vec<(String, String)> =
            sqlx::query_as(settings).fetch_all(&pool).await.unwrap();
        let tags_before: Vec<(i64, String, String)> =
            sqlx::query_as(tags).fetch_all(&pool).await.unwrap();
        let playlists_before: Vec<PlaylistRow> =
            sqlx::query_as(playlists).fetch_all(&pool).await.unwrap();

        let sql = std::fs::read_to_string("./migrations/0032_eq_presets.sql").unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&pool)
            .await
            .expect("0032 should apply to a populated database");

        let settings_after: Vec<(String, String)> =
            sqlx::query_as(settings).fetch_all(&pool).await.unwrap();
        let tags_after: Vec<(i64, String, String)> =
            sqlx::query_as(tags).fetch_all(&pool).await.unwrap();
        let playlists_after: Vec<PlaylistRow> =
            sqlx::query_as(playlists).fetch_all(&pool).await.unwrap();
        assert_eq!(settings_before, settings_after, "0032 changed a setting, the curve included");
        assert_eq!(tags_before, tags_after, "0032 changed a tag");
        assert_eq!(playlists_before, playlists_after, "0032 changed a playlist");

        let presets: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM eq_presets")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(presets, 0, "the presets start empty: none is made from the current curve");

        // The table's own rule: one preset per name key.
        sqlx::query("INSERT INTO eq_presets (name, name_key, gains) VALUES ('Night', 'night', '[]')")
            .execute(&pool)
            .await
            .expect("a well-formed preset");
        let taken = sqlx::query(
            "INSERT INTO eq_presets (name, name_key, gains) VALUES ('NIGHT', 'night', '[]')",
        )
        .execute(&pool)
        .await;
        assert!(taken.is_err(), "a second preset with the same name key must be refused");
        let created_at: i64 = sqlx::query_scalar("SELECT created_at FROM eq_presets")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(created_at > 0, "created_at defaults to now");
    }

    /// Migration files are checksummed byte for byte, and an existing library
    /// refuses to open when an applied one no longer matches. Git on Windows
    /// rewrites line endings on checkout (`core.autocrlf`), which turned every
    /// file to CRLF and locked the installed app out of its own library while
    /// the SQL was unchanged. `.gitattributes` pins them to LF; this is the
    /// alarm if that ever stops holding.
    #[test]
    fn migration_files_keep_lf_line_endings() {
        let mut crlf: Vec<String> = std::fs::read_dir("./migrations")
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| std::fs::read(path).unwrap().contains(&b'\r'))
            .map(|path| path.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        crlf.sort();
        assert!(crlf.is_empty(), "migrations with CRLF line endings: {crlf:?}");
    }

    fn sha384(text: &str) -> Vec<u8> {
        use sha2::{Digest, Sha384};
        Sha384::digest(text).to_vec()
    }

    async fn record_checksum(dir: &Path, version: i64, checksum: Vec<u8>) {
        let db = init(dir).await.unwrap();
        sqlx::query("UPDATE _sqlx_migrations SET checksum = ? WHERE version = ?")
            .bind(checksum)
            .bind(version)
            .execute(&db.pool)
            .await
            .unwrap();
        db.pool.close().await;
    }

    /// The library that locked the installed app out: migration 24 had been
    /// applied from a CRLF copy of the file, and the build carried the LF one.
    /// Same SQL, different bytes -- so it opens, and the record is corrected.
    #[tokio::test]
    async fn a_migration_recorded_with_other_line_endings_still_opens() {
        let dir = std::env::temp_dir().join("music-app-db-line-endings");
        let _ = std::fs::remove_dir_all(&dir);

        let lf = std::fs::read_to_string("./migrations/0024_file_tags.sql").unwrap();
        record_checksum(&dir, 24, sha384(&lf.replace('\n', "\r\n"))).await;

        let db = init(&dir).await.expect("a line-ending difference must not lock the library");
        let recorded: Vec<u8> =
            sqlx::query_scalar("SELECT checksum FROM _sqlx_migrations WHERE version = 24")
                .fetch_one(&db.pool)
                .await
                .unwrap();
        assert_eq!(recorded, sha384(&lf));

        db.pool.close().await;
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The guard the repair must keep: a migration whose SQL really changed
    /// after it was applied is still refused, and its record left alone.
    #[tokio::test]
    async fn a_migration_that_really_changed_is_still_refused() {
        let dir = std::env::temp_dir().join("music-app-db-changed-migration");
        let _ = std::fs::remove_dir_all(&dir);

        let other = sha384("ALTER TABLE tracks ADD COLUMN something_else TEXT;\n");
        record_checksum(&dir, 24, other.clone()).await;

        let refused = init(&dir).await.err().expect("a changed migration must be refused");
        assert!(refused.to_string().contains("migration 24"), "{refused}");

        let options = SqliteConnectOptions::new().filename(dir.join("library.db"));
        let pool = SqlitePoolOptions::new().connect_with(options).await.unwrap();
        let recorded: Vec<u8> =
            sqlx::query_scalar("SELECT checksum FROM _sqlx_migrations WHERE version = 24")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(recorded, other, "the record of a real change must not be rewritten");

        pool.close().await;
        let _ = std::fs::remove_dir_all(&dir);
    }
}
