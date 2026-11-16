//! Tag filtering and full-text search, against real SQLite with real
//! migrations.
//!
//! Everything interesting here is SQL: relational division for AND-semantics,
//! FTS5 diacritic folding, and the triggers that keep the index honest. None of
//! it can be verified without a database.

use sqlx::SqlitePool;

async fn fixture(name: &str) -> (music_core::db::Db, std::path::PathBuf) {
    let base = std::env::temp_dir().join(format!("music-app-query-{name}"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let db = music_core::db::init(&base).await.unwrap();
    (db, base)
}

async fn add_track(pool: &SqlitePool, title: &str, artist: Option<&str>, album: Option<&str>) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO tracks (source, title, artist, album, local_path, state)
         VALUES ('local', ?, ?, ?, ?, 'present') RETURNING id",
    )
    .bind(title)
    .bind(artist)
    .bind(album)
    .bind(format!("D:\\music\\{title}.mp3"))
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn add_tag(pool: &SqlitePool, name: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO tags (name, name_key) VALUES (?, ?)
         ON CONFLICT (name_key) DO UPDATE SET name = name RETURNING id",
    )
    .bind(name)
    .bind(name.trim().to_lowercase())
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn tag_track(pool: &SqlitePool, track: i64, tag: i64) {
    sqlx::query("INSERT INTO track_tags (track_id, tag_id) VALUES (?, ?)")
        .bind(track)
        .bind(tag)
        .execute(pool)
        .await
        .unwrap();
}

/// The same expression `to_fts_expression` builds.
fn fts(input: &str) -> String {
    input
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| format!("\"{t}\"*"))
        .collect::<Vec<_>>()
        .join(" AND ")
}

async fn search(pool: &SqlitePool, query: &str) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT t.title FROM tracks t
         JOIN tracks_fts ON tracks_fts.rowid = t.id
         WHERE tracks_fts MATCH ?
         ORDER BY bm25(tracks_fts, 10.0, 5.0, 2.0)",
    )
    .bind(fts(query))
    .fetch_all(pool)
    .await
    .unwrap()
}

// --- full-text search --------------------------------------------------

/// The reason for `remove_diacritics 2`: nobody types the accent.
#[tokio::test]
async fn search_ignores_accents_in_both_directions() {
    let (db, base) = fixture("accents").await;
    add_track(&db.pool, "Canción Triste", Some("Café Tacvba"), None).await;

    assert_eq!(search(&db.pool, "cancion").await.len(), 1, "unaccented query");
    assert_eq!(search(&db.pool, "canción").await.len(), 1, "accented query");
    assert_eq!(search(&db.pool, "cafe").await.len(), 1, "artist, unaccented");

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

#[tokio::test]
async fn search_matches_prefixes_so_it_works_while_typing() {
    let (db, base) = fixture("prefix").await;
    add_track(&db.pool, "Paranoid Android", Some("Radiohead"), None).await;

    for query in ["par", "para", "parano", "radioh"] {
        assert_eq!(search(&db.pool, query).await.len(), 1, "query {query}");
    }

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

#[tokio::test]
async fn multiple_words_narrow_rather_than_widen() {
    let (db, base) = fixture("narrow").await;
    add_track(&db.pool, "Paranoid Android", Some("Radiohead"), None).await;
    add_track(&db.pool, "Paranoid", Some("Black Sabbath"), None).await;

    assert_eq!(search(&db.pool, "paranoid").await.len(), 2);
    assert_eq!(
        search(&db.pool, "paranoid radiohead").await.len(),
        1,
        "adding a word must AND, not OR"
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// Editing a title must be searchable immediately -- that is what the AFTER
/// UPDATE trigger is for.
#[tokio::test]
async fn editing_a_track_updates_the_index() {
    let (db, base) = fixture("update").await;
    let id = add_track(&db.pool, "Wrong Title", Some("Someone"), None).await;

    sqlx::query("UPDATE tracks SET title = 'Bohemian Rhapsody' WHERE id = ?")
        .bind(id)
        .execute(&db.pool)
        .await
        .unwrap();

    assert_eq!(search(&db.pool, "bohemian").await.len(), 1, "new title found");
    assert!(
        search(&db.pool, "wrong").await.is_empty(),
        "the old title must be gone from the index"
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// The scanner touches these columns for every unchanged file on every rescan.
/// The trigger is scoped to the indexed columns so that stays cheap -- and, as
/// this checks, correct.
#[tokio::test]
async fn a_scan_style_update_leaves_the_index_intact() {
    let (db, base) = fixture("scan-update").await;
    add_track(&db.pool, "Paranoid Android", Some("Radiohead"), None).await;

    sqlx::query("UPDATE tracks SET last_seen_scan = 42, state = 'present'")
        .execute(&db.pool)
        .await
        .unwrap();

    assert_eq!(
        search(&db.pool, "paranoid").await.len(),
        1,
        "an unrelated column change must not disturb the index"
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

#[tokio::test]
async fn a_deleted_track_leaves_the_index() {
    let (db, base) = fixture("delete").await;
    let id = add_track(&db.pool, "Temporary", None, None).await;

    sqlx::query("DELETE FROM tracks WHERE id = ?")
        .bind(id)
        .execute(&db.pool)
        .await
        .unwrap();

    assert!(search(&db.pool, "temporary").await.is_empty());

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// Weighting exists so a title match beats an album match on the same word.
#[tokio::test]
async fn a_title_hit_outranks_an_album_hit() {
    let (db, base) = fixture("ranking").await;
    add_track(&db.pool, "Something Else", Some("A"), Some("Grace")).await;
    add_track(&db.pool, "Grace", Some("B"), Some("Other")).await;

    let results = search(&db.pool, "grace").await;

    assert_eq!(results.len(), 2);
    assert_eq!(results[0], "Grace", "the title match should rank first");

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

// --- tag filtering -----------------------------------------------------

async fn by_tags_all(pool: &SqlitePool, tags: &[i64]) -> Vec<String> {
    // The same relational division `query_library` builds.
    let placeholders = tags.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
    let sql = format!(
        "SELECT t.title FROM tracks t
         JOIN track_tags tt ON tt.track_id = t.id
         WHERE tt.tag_id IN ({placeholders})
         GROUP BY t.id
         HAVING COUNT(DISTINCT tt.tag_id) = ?
         ORDER BY t.title"
    );

    let mut query = sqlx::query_scalar(sqlx::AssertSqlSafe(sql));
    for tag in tags {
        query = query.bind(*tag);
    }
    query.bind(tags.len() as i64).fetch_all(pool).await.unwrap()
}

#[tokio::test]
async fn filtering_by_several_tags_requires_all_of_them() {
    let (db, base) = fixture("tags-and").await;

    let chill = add_tag(&db.pool, "Chill").await;
    let spanish = add_tag(&db.pool, "Spanish").await;

    let both = add_track(&db.pool, "Both", None, None).await;
    let only_chill = add_track(&db.pool, "OnlyChill", None, None).await;

    tag_track(&db.pool, both, chill).await;
    tag_track(&db.pool, both, spanish).await;
    tag_track(&db.pool, only_chill, chill).await;

    assert_eq!(by_tags_all(&db.pool, &[chill]).await, vec!["Both", "OnlyChill"]);
    assert_eq!(
        by_tags_all(&db.pool, &[chill, spanish]).await,
        vec!["Both"],
        "AND semantics: only the track carrying both"
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// The whole point of `name_key`: SQLite's NOCASE would fold neither of these.
#[tokio::test]
async fn accented_tag_names_do_not_duplicate() {
    let (db, base) = fixture("tag-case").await;

    let first = add_tag(&db.pool, "Canción").await;
    let second = add_tag(&db.pool, "CANCIÓN").await;
    let third = add_tag(&db.pool, "  canción  ").await;

    assert_eq!(first, second, "case must not create a second tag");
    assert_eq!(first, third, "nor should surrounding space");

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tags")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(count, 1);

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

#[tokio::test]
async fn deleting_a_tag_keeps_the_tracks() {
    let (db, base) = fixture("tag-delete").await;

    let tag = add_tag(&db.pool, "Temporary").await;
    let track = add_track(&db.pool, "Kept", None, None).await;
    tag_track(&db.pool, track, tag).await;

    sqlx::query("DELETE FROM tags WHERE id = ?")
        .bind(tag)
        .execute(&db.pool)
        .await
        .unwrap();

    let links: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM track_tags")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    let tracks: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tracks")
        .fetch_one(&db.pool)
        .await
        .unwrap();

    assert_eq!(links, 0);
    assert_eq!(tracks, 1);

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

// --- creating a tag on its own -------------------------------------------

/// The same rules as assigning one: trimmed, folded for uniqueness, and a
/// name already taken hands back that tag rather than a second one.
#[tokio::test]
async fn a_tag_can_be_created_without_a_song() {
    let (db, base) = fixture("tag-create").await;

    let created = music_core::tags::create(&db.pool, "  Late Night ").await.unwrap();
    assert_eq!(created.name, "Late Night", "surrounding space is trimmed");
    assert_eq!(created.track_count, 0, "no song carries it yet");

    let again = music_core::tags::create(&db.pool, "LATE NIGHT").await.unwrap();
    assert_eq!(again.id, created.id, "a taken name returns that tag");
    assert_eq!(again.name, "Late Night", "and keeps the spelling it was made with");

    assert!(music_core::tags::create(&db.pool, "   ").await.is_err(), "a blank name");
    assert!(
        music_core::tags::create(&db.pool, &"x".repeat(61)).await.is_err(),
        "a name past the limit"
    );

    let listed = music_core::tags::list(&db.pool).await.unwrap();
    assert_eq!(listed.len(), 1);

    // Assigning by the same name afterwards finds it rather than making another.
    let track = add_track(&db.pool, "Song", None, None).await;
    let assigned = music_core::tags::assign(&db.pool, track, "late night").await.unwrap();
    assert_eq!(assigned.id, created.id);
    assert_eq!(assigned.track_count, 1);

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

// --- the library query's tag filter ----------------------------------------

/// Tags Chill, Spanish and Live over six songs; `Gone` is not in the library.
async fn tag_fixture(name: &str) -> (music_core::db::Db, std::path::PathBuf, [i64; 3]) {
    let (db, base) = fixture(name).await;
    let chill = add_tag(&db.pool, "Chill").await;
    let spanish = add_tag(&db.pool, "Spanish").await;
    let live = add_tag(&db.pool, "Live").await;

    for (title, tags) in [
        ("ChillSpanish", vec![chill, spanish]),
        ("Chill", vec![chill]),
        ("Spanish", vec![spanish]),
        ("ChillLive", vec![chill, live]),
        ("Bare", vec![]),
        ("Gone", vec![chill]),
    ] {
        let track = add_track(&db.pool, title, None, None).await;
        for tag in tags {
            tag_track(&db.pool, track, tag).await;
        }
    }
    sqlx::query("UPDATE tracks SET in_library = 0 WHERE title = 'Gone'")
        .execute(&db.pool)
        .await
        .unwrap();

    (db, base, [chill, spanish, live])
}

fn titles(tracks: Vec<music_core::tracks::Track>) -> Vec<String> {
    tracks.into_iter().map(|t| t.title).collect()
}

async fn by_query(pool: &SqlitePool, tags: &[i64], mode: music_core::search::TagMode) -> Vec<String> {
    let sort = Some(music_core::search::Sort::Title);
    titles(music_core::search::query(pool, None, tags, Some(mode), sort, None).await.unwrap())
}

/// Pins today's include + Any / All, so the new filters stay additive.
#[tokio::test]
async fn including_tags_with_any_or_all_is_unchanged() {
    use music_core::search::TagMode;
    let (db, base, [chill, spanish, _]) = tag_fixture("tags-include").await;

    assert_eq!(
        by_query(&db.pool, &[], TagMode::All).await,
        ["Bare", "Chill", "ChillLive", "ChillSpanish", "Spanish"],
        "no tags: the whole library, nothing outside it"
    );
    assert_eq!(by_query(&db.pool, &[chill], TagMode::All).await, ["Chill", "ChillLive", "ChillSpanish"]);
    assert_eq!(by_query(&db.pool, &[chill, spanish], TagMode::All).await, ["ChillSpanish"]);
    assert_eq!(
        by_query(&db.pool, &[chill, spanish], TagMode::Any).await,
        ["Chill", "ChillLive", "ChillSpanish", "Spanish"]
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

async fn by_filter(pool: &SqlitePool, search: Option<&str>, filter: music_core::search::TagFilter) -> Vec<String> {
    let sort = Some(music_core::search::Sort::Title);
    titles(music_core::search::query_filtered(pool, search, &filter, sort, None).await.unwrap())
}

/// Leaving a tag out drops every song carrying it, whatever else it carries
/// and whatever the match.
#[tokio::test]
async fn an_excluded_tag_leaves_its_songs_out() {
    use music_core::search::{TagFilter, TagMode};
    let (db, base, [chill, spanish, live]) = tag_fixture("tags-exclude").await;

    let only_out = TagFilter { exclude: vec![live], ..Default::default() };
    assert_eq!(
        by_filter(&db.pool, None, only_out).await,
        ["Bare", "Chill", "ChillSpanish", "Spanish"],
        "nothing included: the library minus the excluded"
    );

    let any = TagFilter { include: vec![chill, spanish], exclude: vec![live], mode: TagMode::Any, ..Default::default() };
    assert_eq!(by_filter(&db.pool, None, any).await, ["Chill", "ChillSpanish", "Spanish"]);

    let all = TagFilter { include: vec![chill], exclude: vec![spanish, live], mode: TagMode::All, ..Default::default() };
    assert_eq!(by_filter(&db.pool, None, all).await, ["Chill"], "several excluded: any one of them is enough");

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// Untagged is songs with no tag at all. Included tags cannot narrow it (the
/// popover clears them), so it wins; an excluded tag changes nothing.
#[tokio::test]
async fn untagged_is_the_songs_with_no_tag() {
    use music_core::search::TagFilter;
    let (db, base, [chill, _, live]) = tag_fixture("tags-untagged").await;

    let untagged = || TagFilter { untagged: true, ..Default::default() };
    assert_eq!(by_filter(&db.pool, None, untagged()).await, ["Bare"]);
    assert_eq!(
        by_filter(&db.pool, None, TagFilter { include: vec![chill], ..untagged() }).await,
        ["Bare"],
        "included tags give way to Untagged"
    );
    assert_eq!(by_filter(&db.pool, None, TagFilter { exclude: vec![live], ..untagged() }).await, ["Bare"]);
    assert!(by_filter(&db.pool, Some("chill"), untagged()).await.is_empty(), "the text search still narrows it");

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// Exact: every included tag and no other.
#[tokio::test]
async fn exact_is_every_included_tag_and_no_other() {
    use music_core::search::{TagFilter, TagMode};
    let (db, base, [chill, spanish, live]) = tag_fixture("tags-exact").await;

    let exact = |include: Vec<i64>| TagFilter { include, mode: TagMode::Exact, ..Default::default() };
    assert_eq!(by_filter(&db.pool, None, exact(vec![chill])).await, ["Chill"]);
    assert_eq!(by_filter(&db.pool, None, exact(vec![chill, spanish])).await, ["ChillSpanish"]);
    assert!(by_filter(&db.pool, None, exact(vec![spanish, live])).await.is_empty());
    assert_eq!(
        by_filter(&db.pool, None, exact(vec![])).await,
        ["Bare", "Chill", "ChillLive", "ChillSpanish", "Spanish"],
        "nothing included: no tag filter, as with Any and All"
    );

    // The older entry point takes the new mode too.
    assert_eq!(by_query(&db.pool, &[chill], TagMode::Exact).await, ["Chill"]);

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}
