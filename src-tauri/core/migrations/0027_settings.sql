-- Domain preferences the core owns: volume, repeat, loudness, folders, resume.
--
-- One row per setting rather than one column per setting, so adding a setting
-- is a change to `settings.rs` and never another migration. The value is JSON
-- text because the settings are not all one type -- a bool, a float, a list of
-- equalizer gains, an object -- and JSON keeps each one's shape. The core
-- decodes every row into its field's Rust type on load, and a row that does
-- not decode falls back to that field's default on its own.
--
-- Keys are the camelCase field names, which are also the keys the old
-- `settings.json` store used, so importing it is a straight copy.
CREATE TABLE settings (
    key   TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);
