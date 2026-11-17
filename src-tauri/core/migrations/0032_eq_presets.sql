-- Equalizer curves the user saved under a name, shown after the app's seven
-- built-in presets. The built-ins are not stored: they are the app's, and
-- live in the frontend's list.
--
-- One row per preset rather than a list inside the `settings` table: a
-- preset is renamed and deleted on its own, so it needs an identity the UI
-- can hold, and a corrupt row then costs one preset instead of every one
-- (a `settings` row that does not decode falls back to its default whole).
--
-- `gains` is the same shape `settings` stores for the current curve
-- (`equalizerGains`): a JSON array of dB, one per band, low to high.
-- `eq_presets.rs` writes it with exactly the core's band count and reads
-- past a row that does not decode or no longer has that count.
--
-- Case-insensitive names through `name_key`, as `tags` does (0005):
-- trimmed and lowercased by Rust's Unicode-aware `to_lowercase()`, where
-- COLLATE NOCASE folds ASCII only.
--
-- AUTOINCREMENT so an id is never reused: the UI deletes after its Undo
-- notice closes, and a reused id could make a late rename or delete reach
-- a different preset.
--
-- Starts empty.
CREATE TABLE eq_presets (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    -- What the user typed, trimmed, with their casing kept for display.
    name       TEXT    NOT NULL,
    -- Trimmed and lowercased. Uniqueness lives here, not on `name`.
    name_key   TEXT    NOT NULL UNIQUE,
    gains      TEXT    NOT NULL,
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
);
