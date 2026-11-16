use serde::{Deserialize, Serialize};
use sqlx::{QueryBuilder, Sqlite, SqlitePool};

use crate::tracks::Track;

/// How multiple selected tags combine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum TagMode {
    /// Tracks carrying every selected tag.
    #[default]
    All,
    /// Tracks carrying any of them.
    Any,
    /// Tracks carrying every selected tag and no other. The library's query
    /// only; a playlist's filter refuses it.
    Exact,
}

/// The library's whole tag filter (refresh S29d): included tags combined by
/// `mode`, tags left out, and Untagged.
#[derive(Debug, Clone, Default)]
pub struct TagFilter {
    pub include: Vec<i64>,
    /// Any one of these on a track leaves it out, whatever the mode.
    pub exclude: Vec<i64>,
    /// Only tracks with no tag at all. Included and excluded tags then have
    /// nothing to say: the popover clears the included ones, and a track with
    /// no tag carries none to leave out.
    pub untagged: bool,
    pub mode: TagMode,
}

/// What the library list is ordered by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum Sort {
    /// Best match while searching, artist/album/title otherwise.
    ///
    /// One option rather than two because they are the same intent -- "put the
    /// most relevant thing first" -- and which one applies is decided by
    /// whether there is a query, not by the user picking again.
    #[default]
    Auto,
    Title,
    Artist,
    /// When it joined the library.
    DateAdded,
    /// When the provider published it. Unknown for most YouTube tracks.
    DateUploaded,
    Duration,
    /// When it was last listened to.
    ///
    /// Trustworthy because of where it is written: `record_play` only fires
    /// after thirty seconds or a natural end, so this means *listened to*
    /// rather than *skipped past while looking for something else*.
    LastPlayed,
    /// How many times it has been listened to, by the same measure.
    PlayCount,
    /// The order the user put them in. Playlists only, and the only sort
    /// under which dragging a row means anything.
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    #[default]
    Asc,
    Desc,
}

impl Sort {
    /// The ORDER BY body for this sort.
    ///
    /// Every branch is a fixed `&'static str` chosen by a match -- nothing the
    /// user typed reaches the SQL. A column name cannot be bound as a
    /// parameter, so this is the only way to keep it injection-proof.
    ///
    /// Unknown values sort last in *both* directions. A NULL upload date means
    /// "not published information", and letting it lead a descending sort would
    /// put the least-known tracks where the newest ones belong.
    pub(crate) fn order_by(self, direction: Direction) -> &'static str {
        let desc = direction == Direction::Desc;
        match self {
            // Handled by the caller, which knows whether a query is present.
            Sort::Auto => "",
            Sort::Title if desc => " ORDER BY t.title COLLATE NOCASE DESC",
            Sort::Title => " ORDER BY t.title COLLATE NOCASE ASC",
            Sort::Artist if desc => {
                " ORDER BY t.artist IS NULL, t.artist COLLATE NOCASE DESC, t.album, t.title"
            }
            Sort::Artist => {
                " ORDER BY t.artist IS NULL, t.artist COLLATE NOCASE ASC, t.album, t.title"
            }
            Sort::DateAdded if desc => " ORDER BY t.date_added DESC, t.id DESC",
            // A tiebreak on id, because a scan stamps a whole folder with the
            // same second and an unstable order makes a list flicker on reload.
            Sort::DateAdded => " ORDER BY t.date_added ASC, t.id ASC",
            Sort::DateUploaded if desc => {
                " ORDER BY t.uploaded_at IS NULL, t.uploaded_at DESC, t.title"
            }
            Sort::DateUploaded => " ORDER BY t.uploaded_at IS NULL, t.uploaded_at ASC, t.title",
            Sort::Duration if desc => {
                " ORDER BY t.duration_secs IS NULL, t.duration_secs DESC, t.title"
            }
            Sort::Duration => " ORDER BY t.duration_secs IS NULL, t.duration_secs ASC, t.title",
            // Never played sorts last either way, for the same reason an
            // unknown upload date does: "no information" is not "longest ago",
            // and letting it lead would bury what was actually played.
            Sort::LastPlayed if desc => " ORDER BY t.last_played IS NULL, t.last_played DESC, t.title",
            Sort::LastPlayed => " ORDER BY t.last_played IS NULL, t.last_played ASC, t.title",
            Sort::PlayCount if desc => " ORDER BY t.play_count DESC, t.title",
            Sort::PlayCount => " ORDER BY t.play_count ASC, t.title",
            // Meaningless outside a playlist, where the caller substitutes the
            // stored order. Falling back to Auto keeps a stale persisted value
            // from reaching the library as an empty ORDER BY.
            Sort::Custom => "",
        }
    }
}

/// Tracks grouped under one artist heading.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ArtistGroup {
    pub artist: String,
    pub tracks: Vec<Track>,
}

const TRACK_COLUMNS: &str =
    "SELECT t.id, t.source, t.title, t.artist, t.album, t.duration_secs, t.state, t.cover_key, \
     t.in_library, t.remote_thumbnail_url, t.date_added, t.last_played, t.play_count \
     FROM tracks t";

/// Turns what the user typed into an FTS5 expression.
///
/// `MATCH` takes an expression, not a literal: a query containing `AND`, `"`,
/// `*` or `AC/DC` is either a syntax error or silently means something else.
/// Each word becomes a quoted prefix term, ANDed together, so typing narrows
/// as you go and nothing the user types can be an operator.
///
/// Returns `None` when there is nothing searchable, so callers can distinguish
/// "no query" from "query that matches nothing".
pub(crate) fn to_fts_expression(input: &str) -> Option<String> {
    let terms: Vec<String> = input
        // `is_alphanumeric` is Unicode-aware, so "canción" stays one term.
        .split(|c: char| !c.is_alphanumeric())
        .filter(|term| !term.is_empty())
        .take(12)
        .map(|term| format!("\"{term}\"*"))
        .collect();

    (!terms.is_empty()).then(|| terms.join(" AND "))
}

/// The library view's one query: optional text search, optional included tags.
///
/// The entry point every caller had before tags could be left out; the same
/// query as [`query_filtered`] with nothing excluded and no Untagged.
pub async fn query(
    pool: &SqlitePool,
    search: Option<&str>,
    tag_ids: &[i64],
    mode: Option<TagMode>,
    sort: Option<Sort>,
    direction: Option<Direction>,
) -> Result<Vec<Track>, String> {
    let filter = TagFilter {
        include: tag_ids.to_vec(),
        mode: mode.unwrap_or_default(),
        ..TagFilter::default()
    };
    query_filtered(pool, search, &filter, sort, direction).await
}

/// The library view's one query: optional text search, optional tag filter.
///
/// Both filters are applied in SQL rather than intersected in Rust, so the
/// database does the set logic and only matching rows cross the boundary.
pub async fn query_filtered(
    pool: &SqlitePool,
    search: Option<&str>,
    filter: &TagFilter,
    sort: Option<Sort>,
    direction: Option<Direction>,
) -> Result<Vec<Track>, String> {
    let mode = filter.mode;
    // Untagged leaves nothing for an included tag to match.
    let tag_ids: &[i64] = if filter.untagged { &[] } else { &filter.include };
    let sort = sort.unwrap_or_default();
    let direction = direction.unwrap_or_default();
    let expression = search.and_then(to_fts_expression);

    // The user typed something, but it was all punctuation.
    if search.is_some_and(|s| !s.trim().is_empty()) && expression.is_none() {
        return Ok(Vec::new());
    }

    // sqlx 0.9 refuses non-'static SQL strings outright, so a dynamic IN list
    // has to be built through QueryBuilder rather than `format!`.
    let mut query: QueryBuilder<Sqlite> = QueryBuilder::new(TRACK_COLUMNS);

    if expression.is_some() {
        query.push(" JOIN tracks_fts ON tracks_fts.rowid = t.id");
    }
    if !tag_ids.is_empty() {
        query.push(" JOIN track_tags tt ON tt.track_id = t.id");
    }

    // Always present, so it opens the WHERE clause and everything else is an
    // AND. The library is the set of tracks the user chose to keep -- a
    // streamed track auditioned from search is a row, but not a member.
    query.push(" WHERE t.in_library = 1");

    if let Some(expression) = &expression {
        query.push(" AND tracks_fts MATCH ").push_bind(expression);
    }

    if !tag_ids.is_empty() {
        query.push(" AND ");
        query.push("tt.tag_id IN (");

        let mut list = query.separated(", ");
        for id in tag_ids {
            list.push_bind(id);
        }
        query.push(")");
    }

    if filter.untagged {
        query.push(" AND NOT EXISTS (SELECT 1 FROM track_tags u WHERE u.track_id = t.id)");
    } else if !filter.exclude.is_empty() {
        query.push(" AND NOT EXISTS (SELECT 1 FROM track_tags x WHERE x.track_id = t.id AND x.tag_id IN (");
        let mut list = query.separated(", ");
        for id in &filter.exclude {
            list.push_bind(id);
        }
        query.push("))");
    }

    if !tag_ids.is_empty() {
        query.push(" GROUP BY t.id");

        if mode != TagMode::Any {
            // Relational division: a row survives only if it matched every
            // selected tag.
            query
                .push(" HAVING COUNT(DISTINCT tt.tag_id) = ")
                .push_bind(tag_ids.len() as i64);
        }
        if mode == TagMode::Exact {
            // ...and carries no tag besides them.
            query
                .push(" AND (SELECT COUNT(*) FROM track_tags e WHERE e.track_id = t.id) = ")
                .push_bind(tag_ids.len() as i64);
        }
    }

    match sort {
        Sort::Auto if expression.is_some() => {
            // Weighted so a title hit outranks an album hit. bm25 returns
            // increasingly negative values for better matches, hence ascending.
            query.push(" ORDER BY bm25(tracks_fts, 10.0, 5.0, 2.0)");
        }
        Sort::Auto => {
            query.push(Sort::Artist.order_by(Direction::Asc));
        }
        chosen => {
            // An explicit choice outranks relevance: the user asked for this
            // order and a search is a filter, not a re-ranking, once they have.
            query.push(chosen.order_by(direction));
        }
    }

    // No limit, deliberately.
    //
    // There was one, of five hundred rows, and it was a lie the UI repeated:
    // the library said "500 songs" however many were actually in it, and
    // adding more changed nothing. It existed because five hundred rows was
    // already more DOM than a list should carry, and the honest fix was never
    // to fetch less -- it was to stop rendering what nobody is looking at.
    //
    // The list is virtualised now, so the count is the truth and the rows off
    // screen cost nothing. What this does cost is the query itself, and that
    // is one indexed scan returning a few hundred bytes per track.

    query
        .build_query_as::<Track>()
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())
}

/// The library grouped under artist headings.
///
/// One query, folded in Rust. Grouping on the lowercased name means "Radiohead"
/// and "radiohead" -- which scanned tags produce all the time -- land together
/// rather than as two headings; the first spelling seen is what gets displayed.
pub async fn group_by_artist(pool: &SqlitePool) -> Result<Vec<ArtistGroup>, String> {
    let tracks: Vec<Track> = sqlx::query_as(
        "SELECT t.id, t.source, t.title, t.artist, t.album, t.duration_secs, t.state, t.cover_key,
                t.in_library, t.remote_thumbnail_url, t.date_added, t.last_played, t.play_count
         FROM tracks t
         WHERE t.in_library = 1
         ORDER BY LOWER(COALESCE(NULLIF(TRIM(t.artist), ''), 'Unknown Artist')),
                  t.album,
                  t.title",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    let mut groups: Vec<ArtistGroup> = Vec::new();

    for track in tracks {
        let display = display_artist(track.artist.as_deref());
        let key = display.to_lowercase();

        match groups.last_mut() {
            // The query ordered by the same key, so equal keys are adjacent.
            Some(group) if group.artist.to_lowercase() == key => group.tracks.push(track),
            _ => groups.push(ArtistGroup {
                artist: display,
                tracks: vec![track],
            }),
        }
    }

    Ok(groups)
}

/// NULL, empty and whitespace-only artists are all "unknown".
fn display_artist(artist: Option<&str>) -> String {
    artist
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .unwrap_or("Unknown Artist")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_word_becomes_a_prefix_term() {
        assert_eq!(
            to_fts_expression("dark side").as_deref(),
            Some(r#""dark"* AND "side"*"#)
        );
    }

    /// The whole reason for sanitising: these are FTS5 operators, not text.
    #[test]
    fn operators_cannot_reach_the_match_expression() {
        let expression = to_fts_expression("AC/DC \"back\" OR *").unwrap();

        assert!(!expression.contains(" OR "), "got: {expression}");
        assert!(!expression.contains("/"), "got: {expression}");
        // Every term is quoted, so none of them can parse as syntax.
        assert!(expression.starts_with('"'), "got: {expression}");
    }

    #[test]
    fn accented_words_stay_whole() {
        let expression = to_fts_expression("canción").unwrap();
        assert_eq!(expression, "\"canción\"*");
    }

    #[test]
    fn a_query_with_nothing_searchable_yields_nothing() {
        assert_eq!(to_fts_expression("   "), None);
        assert_eq!(to_fts_expression("--- ***"), None);
        assert_eq!(to_fts_expression(""), None);
    }

    #[test]
    fn unknown_artists_share_one_heading() {
        assert_eq!(display_artist(None), "Unknown Artist");
        assert_eq!(display_artist(Some("")), "Unknown Artist");
        assert_eq!(display_artist(Some("   ")), "Unknown Artist");
    }

    #[test]
    fn surrounding_space_does_not_split_an_artist() {
        assert_eq!(display_artist(Some("Radiohead ")), "Radiohead");
        assert_eq!(display_artist(Some(" Radiohead")), "Radiohead");
    }
}

#[cfg(test)]
mod sort_tests {
    use super::*;
    use sqlx::SqlitePool;

    /// Runs the real ORDER BY against real SQLite.
    ///
    /// Not a string comparison: the behaviour worth pinning is where NULLs
    /// land, and only the database can answer that. SQLite sorts NULL *first*
    /// ascending, which is the opposite of what "oldest first" should mean for
    /// a date nobody knows.
    async fn ordered(pool: &SqlitePool, sort: Sort, direction: Direction) -> Vec<String> {
        let sql = format!("SELECT t.title FROM tracks t{}", sort.order_by(direction));
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_all(pool)
            .await
            .unwrap()
    }

    async fn fixture(name: &str) -> SqlitePool {
        let dir = std::env::temp_dir().join(format!("music-app-sort-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let pool = crate::db::init(&dir).await.unwrap().pool;

        // Deliberately mixed: one with everything, one missing the dates, one
        // with a lowercase title so casing is exercised too.
        for (title, uploaded, duration, added) in [
            ("beta", Some(2_000i64), Some(300i64), 100i64),
            ("Alpha", Some(1_000), Some(100), 300),
            ("Gamma", None, None, 200),
        ] {
            sqlx::query(
                "INSERT INTO tracks (source, title, local_path, state, uploaded_at, \
                 duration_secs, date_added) VALUES ('local', ?, ?, 'present', ?, ?, ?)",
            )
            .bind(title)
            .bind(format!("D:\\music\\{title}.mp3"))
            .bind(uploaded)
            .bind(duration)
            .bind(added)
            .execute(&pool)
            .await
            .unwrap();
        }

        pool
    }

    #[tokio::test]
    async fn titles_sort_case_insensitively_in_both_directions() {
        let pool = fixture("title").await;

        // "beta" between "Alpha" and "Gamma" is the whole point: a binary sort
        // would put every lowercase title after every uppercase one.
        assert_eq!(
            ordered(&pool, Sort::Title, Direction::Asc).await,
            ["Alpha", "beta", "Gamma"]
        );
        assert_eq!(
            ordered(&pool, Sort::Title, Direction::Desc).await,
            ["Gamma", "beta", "Alpha"]
        );
    }

    #[tokio::test]
    async fn date_added_orders_by_when_it_joined_the_library() {
        let pool = fixture("added").await;

        assert_eq!(
            ordered(&pool, Sort::DateAdded, Direction::Asc).await,
            ["beta", "Gamma", "Alpha"]
        );
        assert_eq!(
            ordered(&pool, Sort::DateAdded, Direction::Desc).await,
            ["Alpha", "Gamma", "beta"]
        );
    }

    /// The one that would be wrong without saying so explicitly.
    #[tokio::test]
    async fn an_unknown_upload_date_sorts_last_whichever_way_round() {
        let pool = fixture("uploaded").await;

        assert_eq!(
            ordered(&pool, Sort::DateUploaded, Direction::Asc).await,
            ["Alpha", "beta", "Gamma"],
            "oldest first must not mean 'the ones we know nothing about'"
        );
        assert_eq!(
            ordered(&pool, Sort::DateUploaded, Direction::Desc).await,
            ["beta", "Alpha", "Gamma"],
            "newest first must not put an unknown date at the top either"
        );
    }

    #[tokio::test]
    async fn an_unknown_duration_also_sorts_last_both_ways() {
        let pool = fixture("duration").await;

        assert_eq!(
            ordered(&pool, Sort::Duration, Direction::Asc).await,
            ["Alpha", "beta", "Gamma"]
        );
        assert_eq!(
            ordered(&pool, Sort::Duration, Direction::Desc).await,
            ["beta", "Alpha", "Gamma"]
        );
    }
}

