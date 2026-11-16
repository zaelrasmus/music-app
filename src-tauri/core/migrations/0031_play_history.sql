-- Keeps one row per play, so the history can show repeats, days and where
-- each play came from. `tracks.last_played` and `tracks.play_count` stay as
-- they are and keep being written: they are what the library sorts by, and
-- clearing this log leaves them alone.
--
-- A play is written in the same transaction that bumps those two columns
-- (`history.rs`), under the same rule: 30 s listened, or the end.
--
-- `track_id` cascades. A play is shown through its track (title, artist,
-- cover); one whose track is gone has nothing left to show, and `tracks.id`
-- is a plain INTEGER PRIMARY KEY, so a kept dangling id could later name a
-- different song. As `playlist_tracks` and `track_tags` do.
--
-- `playlist_id` is set to NULL instead: deleting a playlist must not erase
-- what was listened to. The play keeps `source = 'playlist'` and the name it
-- was played under in `context_name`.
--
-- `source` is only what the core can tell: what the caller of `play_queue`
-- said it was playing (library, playlist, search), the autoplay station it
-- started itself (radio), a track the listener queued by hand (queue), and
-- unknown for everything else, which includes every play logged before a
-- caller says where it is.
--
-- AUTOINCREMENT so an id is never reused after "Clear history": the UI pages
-- with the id of the last row it holds, and a reused one would point into
-- newer plays.
--
-- Starts empty. Nothing is backfilled from `tracks.last_played`: that is one
-- time per track, not one row per play, and a count cannot say when the
-- other plays were.
CREATE TABLE plays (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    track_id     INTEGER NOT NULL REFERENCES tracks(id)    ON DELETE CASCADE,
    -- Unix seconds, as `tracks.last_played`, and the same value written there.
    played_at    INTEGER NOT NULL,
    source       TEXT    NOT NULL
        CHECK (source IN ('library', 'playlist', 'search', 'radio', 'queue', 'unknown')),
    playlist_id  INTEGER REFERENCES playlists(id) ON DELETE SET NULL,
    -- The queue's "Next from ..." name when it played, for the source mark.
    context_name TEXT,

    CHECK (playlist_id IS NULL OR source = 'playlist')
);

-- Newest first, which is the only order the history is read in. `id` breaks
-- ties between plays logged in the same second.
CREATE INDEX idx_plays_newest ON plays (played_at DESC, id DESC);

-- Without these, deleting a track or a playlist scans the whole log for the
-- rows its foreign key has to reach.
CREATE INDEX idx_plays_track ON plays (track_id);
CREATE INDEX idx_plays_playlist ON plays (playlist_id);
