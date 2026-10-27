//! Synthetic library. Each track is built from its index on demand, so the
//! 10,000-row list never holds 10,000 strings.

pub const TRACK_COUNT: usize = 10_000;

const ADJECTIVES: [&str; 16] = [
    "Silver", "Quiet", "Electric", "Hollow", "Golden", "Distant", "Velvet", "Broken", "Midnight",
    "Paper", "Crimson", "Northern", "Slow", "Glass", "Wild", "Last",
];
const NOUNS: [&str; 16] = [
    "River", "Signal", "Harbor", "Orbit", "Summer", "Engine", "Lanterns", "Static", "Garden",
    "Satellite", "Echoes", "Highway", "Tides", "Window", "Fever", "Horizon",
];
const ARTISTS: [&str; 24] = [
    "The Low Hours",
    "Mara Vell",
    "Kite District",
    "Odd Weather",
    "Juno Park",
    "Sable & Finch",
    "Northbound",
    "Lina Kovač",
    "Glass Animals Club",
    "Theo Marsh",
    "Paper Moons",
    "Velvet Static",
    "Ines Duarte",
    "Coastline",
    "Radio Fjord",
    "Amaro",
    "The Lanterns",
    "Saskia Bloom",
    "Grey Harbor",
    "Nico Ferrante",
    "Hollow Pines",
    "Mirelle",
    "Orbit Kids",
    "Felix Aurand",
];
const ALBUM_WORDS: [&str; 12] = [
    "Nocturnes", "Field Notes", "Afterglow", "Dry Season", "Low Tide", "Blue Hour", "Small Hours",
    "Open Water", "Long Way Home", "Weathervane", "Second Light", "Underpass",
];

pub struct Track {
    pub title: String,
    pub artist: &'static str,
    pub album: String,
    pub duration_secs: u32,
}

/// Spreads consecutive indexes so neighbouring rows don't look alike.
fn mix(ix: usize, salt: usize) -> usize {
    (ix.wrapping_mul(2_654_435_761).wrapping_add(salt.wrapping_mul(40_503))) >> 7
}

pub fn track(ix: usize) -> Track {
    let adjective = ADJECTIVES[mix(ix, 1) % ADJECTIVES.len()];
    let noun = NOUNS[mix(ix, 2) % NOUNS.len()];
    // An album is a run of about a dozen tracks by one artist.
    let album_ix = ix / 12;
    let artist = ARTISTS[mix(album_ix, 3) % ARTISTS.len()];
    let album = ALBUM_WORDS[mix(album_ix, 4) % ALBUM_WORDS.len()];
    Track {
        title: format!("{adjective} {noun}"),
        artist,
        album: format!("{album} ({})", 1990 + album_ix % 35),
        duration_secs: 120 + (mix(ix, 5) % 240) as u32,
    }
}

pub fn format_time(secs: f32) -> String {
    let total = secs.max(0.) as u32;
    format!("{}:{:02}", total / 60, total % 60)
}
