-- Gives every playlist an identity that survives leaving this database.
--
-- `id` is assigned by SQLite on each device, so playlist 7 on the desktop and
-- playlist 7 on the phone are unrelated, and the name is no identity either:
-- two playlists called "Chill" are allowed on purpose. An export therefore
-- carries `sync_id`, and an import replaces the playlist with the same
-- `sync_id` -- never one that merely shares a name.
--
-- 128 random bits as 32 lowercase hex digits. Random rather than derived, so
-- two devices that each make a playlist offline can never pick the same one.
ALTER TABLE playlists ADD COLUMN sync_id TEXT;

UPDATE playlists SET sync_id = lower(hex(randomblob(16))) WHERE sync_id IS NULL;

-- A trigger rather than a column default: ALTER TABLE cannot add a column
-- whose default is an expression, and this way no INSERT anywhere has to know
-- the column exists. An insert that names its own `sync_id` -- an import --
-- keeps it.
CREATE TRIGGER playlists_sync_id_ai AFTER INSERT ON playlists
WHEN NEW.sync_id IS NULL
BEGIN
    UPDATE playlists SET sync_id = lower(hex(randomblob(16))) WHERE id = NEW.id;
END;

CREATE UNIQUE INDEX idx_playlists_sync_id ON playlists (sync_id);
