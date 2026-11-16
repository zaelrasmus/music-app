-- Lets a playlist carry a short description, shown under its name.
--
-- One nullable column: NULL is no description. The core stores it trimmed
-- and never as an empty string (clearing it writes NULL), and caps its
-- length (`playlists.rs`), so the column itself needs no CHECK.
--
-- Every existing playlist starts without one; no row is rewritten. Kept on
-- this device only: an export does not carry it, and an import that
-- replaces a playlist leaves its description where it was.
ALTER TABLE playlists ADD COLUMN description TEXT;
