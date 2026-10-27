"""Fill an isolated Tauri library with the prototype's 10,000 synthetic tracks.

Usage:
    python -I seed-tauri-library.py <data dir>

<data dir> is the folder given to the Tauri app as MUSIC_APP_DATA_DIR. Start
the app once with that variable set so it creates library.db and applies its
migrations, close it, then run this script.

The tracks mirror src/tracks.rs exactly, so both apps show the same rows.
They point at files that do not exist (Z:/bench/...), and the database has no
library folders, so no scan ever runs against them.

Refuses to touch the real app data folder, and refuses a library that
already has tracks.
"""

import os
import sqlite3
import sys
from pathlib import Path

TRACK_COUNT = 10_000

ADJECTIVES = ["Silver", "Quiet", "Electric", "Hollow", "Golden", "Distant", "Velvet", "Broken",
              "Midnight", "Paper", "Crimson", "Northern", "Slow", "Glass", "Wild", "Last"]
NOUNS = ["River", "Signal", "Harbor", "Orbit", "Summer", "Engine", "Lanterns", "Static", "Garden",
         "Satellite", "Echoes", "Highway", "Tides", "Window", "Fever", "Horizon"]
ARTISTS = ["The Low Hours", "Mara Vell", "Kite District", "Odd Weather", "Juno Park",
           "Sable & Finch", "Northbound", "Lina Kovač", "Glass Animals Club", "Theo Marsh",
           "Paper Moons", "Velvet Static", "Ines Duarte", "Coastline", "Radio Fjord", "Amaro",
           "The Lanterns", "Saskia Bloom", "Grey Harbor", "Nico Ferrante", "Hollow Pines",
           "Mirelle", "Orbit Kids", "Felix Aurand"]
ALBUM_WORDS = ["Nocturnes", "Field Notes", "Afterglow", "Dry Season", "Low Tide", "Blue Hour",
               "Small Hours", "Open Water", "Long Way Home", "Weathervane", "Second Light",
               "Underpass"]

MASK_64 = (1 << 64) - 1


def mix(ix: int, salt: int) -> int:
    """Same as `mix` in src/tracks.rs (64-bit wrapping arithmetic)."""
    return (((ix * 2_654_435_761) & MASK_64) + salt * 40_503 & MASK_64) >> 7


def track(ix: int) -> tuple[str, str, str, int]:
    adjective = ADJECTIVES[mix(ix, 1) % len(ADJECTIVES)]
    noun = NOUNS[mix(ix, 2) % len(NOUNS)]
    album_ix = ix // 12
    artist = ARTISTS[mix(album_ix, 3) % len(ARTISTS)]
    album = ALBUM_WORDS[mix(album_ix, 4) % len(ALBUM_WORDS)]
    return (f"{adjective} {noun}", artist, f"{album} ({1990 + album_ix % 35})",
            120 + mix(ix, 5) % 240)


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    data_dir = Path(sys.argv[1]).resolve()
    real = Path(os.environ.get("APPDATA", "")) / "com.kiza2.music-app"
    if os.environ.get("APPDATA") and (data_dir == real.resolve() or real.resolve() in data_dir.parents):
        print(f"refusing: {data_dir} is inside the real app data folder {real}")
        return 1
    db_path = data_dir / "library.db"
    if not db_path.exists():
        print(f"no {db_path}: start the app once with MUSIC_APP_DATA_DIR={data_dir} first")
        return 1

    db = sqlite3.connect(db_path)
    try:
        existing = db.execute("SELECT COUNT(*) FROM tracks").fetchone()[0]
        if existing:
            print(f"refusing: {db_path} already has {existing} tracks")
            return 1
        with db:
            db.executemany(
                "INSERT INTO tracks (source, title, artist, album, duration_secs, local_path, state)"
                " VALUES ('local', ?, ?, ?, ?, ?, 'present')",
                ((*track(ix), f"Z:/bench/{ix:05}.flac") for ix in range(TRACK_COUNT)),
            )
        count = db.execute("SELECT COUNT(*) FROM tracks WHERE in_library = 1").fetchone()[0]
        first = db.execute("SELECT title, artist, album FROM tracks ORDER BY id LIMIT 1").fetchone()
        print(f"seeded {count} tracks into {db_path}; first: {first}")
    finally:
        db.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
