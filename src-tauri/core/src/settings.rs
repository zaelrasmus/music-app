//! Domain preferences: how loud, which device, what repeats, where things go.
//!
//! These used to live only in the frontend's `settings.json` store, and the
//! frontend pushed each one to the core at startup. The core owns them now, in
//! the `settings` table, so any shell starts from the same answers. Presentation
//! preferences -- sort orders, sidebar width, which panels show -- are not here:
//! they mean nothing outside the UI that draws them.
//!
//! Every field is declared once, in the `settings!` table at the bottom of this
//! file, as `Variant / field / "key": Type = default`. From that one line the
//! macro builds the [`Settings`] field, its default, its storage key and a
//! [`Setting`] variant carrying a value of exactly that type. Writing goes
//! through [`save`], which only takes a [`Setting`] -- so a key and the type of
//! its value cannot disagree: `Setting::Volume(true)` does not compile, and
//! there is no string-keyed write to get wrong. The alternative of a
//! `save_field(key, &value)` behind per-field helpers keeps the raw function
//! one typo away; a generic `save<K>` needs a marker type per field for the
//! same guarantee. One enum gives it with nothing to keep in step by hand.
//!
//! Reading is the other half of the same promise: [`load`] decodes each row
//! into its own field's type and falls back to that field's default when it
//! cannot, so one corrupt row costs one setting, never all of them.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::SqlitePool;
use ts_rs::TS;

use crate::player::RepeatMode;

/// Where the last session left off, so the player bar can put it back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Resume {
    pub track_id: i64,
    pub position_secs: f64,
}

/// Marks that the old `settings.json` has been imported, successful or not.
/// Not a field name, so [`load`] skips it like any other unknown key.
const LEGACY_IMPORTED: &str = "__legacyImported";

/// Why a `(key, value)` pair could not become a [`Setting`].
#[derive(Debug, PartialEq)]
enum Rejected {
    /// Not a domain setting at all -- a presentation key, or something stale.
    UnknownKey,
    /// The right key holding a value of the wrong shape.
    WrongType,
}

macro_rules! settings {
    ($(
        $(#[$doc:meta])*
        $variant:ident / $field:ident / $key:literal : $ty:ty = $default:expr
    ),* $(,)?) => {
        /// Every domain preference, with its value or its default.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub struct Settings {
            $( $(#[$doc])* pub $field: $ty, )*
        }

        impl Default for Settings {
            fn default() -> Self {
                Self { $( $field: $default, )* }
            }
        }

        /// One setting and its new value, typed by the field it belongs to.
        #[derive(Debug, Clone, PartialEq)]
        pub enum Setting {
            $( $variant($ty), )*
        }

        #[cfg(test)]
        const KEYS: &[&str] = &[$( $key ),*];

        impl Setting {
            /// The row key, which is also the field's camelCase name.
            pub fn key(&self) -> &'static str {
                match self {
                    $( Self::$variant(_) => $key, )*
                }
            }

            fn to_json(&self) -> String {
                let encoded = match self {
                    $( Self::$variant(value) => serde_json::to_string(value), )*
                };
                // Every field type is plain data: numbers, strings, options,
                // lists and a struct of those. None of them can fail to encode.
                encoded.expect("settings encode as JSON")
            }

            fn decode(key: &str, value: Value) -> Result<Self, Rejected> {
                match key {
                    $( $key => serde_json::from_value::<$ty>(value)
                        .map(Self::$variant)
                        .map_err(|_| Rejected::WrongType), )*
                    _ => Err(Rejected::UnknownKey),
                }
            }
        }

        impl Settings {
            pub(crate) fn apply(&mut self, setting: Setting) {
                match setting {
                    $( Setting::$variant(value) => self.$field = value, )*
                }
            }
        }
    };
}

settings! {
    /// Linear gain, 0 to 1.
    Volume / volume / "volume": f32 = 1.0,
    Muted / muted / "muted": bool = false,
    Repeat / repeat / "repeat": RepeatMode = RepeatMode::Off,
    Shuffle / shuffle / "shuffle": bool = false,
    /// Passes audio through untouched by default, like every other player.
    VolumeCeilingDb / volume_ceiling_db / "volumeCeilingDb": f64 = 0.0,
    NormalizeLoudness / normalize_loudness / "normalizeLoudness": bool = false,
    /// Where YouTube and Spotify sit.
    TargetLufs / target_lufs / "targetLufs": f64 = -14.0,
    Gapless / gapless / "gapless": bool = true,
    TrimSilence / trim_silence / "trimSilence": bool = true,
    /// `None` follows the system default device.
    OutputDevice / output_device / "outputDevice": Option<String> = None,
    /// `None` is the flat curve.
    EqualizerGains / equalizer_gains / "equalizerGains": Option<Vec<f64>> = None,
    EqualizerEnabled / equalizer_enabled / "equalizerEnabled": bool = false,
    KeepAbandoned / keep_abandoned / "keepAbandoned": bool = false,
    AudioCacheLimitBytes / audio_cache_limit_bytes / "audioCacheLimitBytes": u64 = 1024 * 1024 * 1024,
    /// `None` is the default folder.
    DownloadFolder / download_folder / "downloadFolder": Option<String> = None,
    /// `None` is the default folder.
    CacheFolder / cache_folder / "cacheFolder": Option<String> = None,
    AutoplayRadio / autoplay_radio / "autoplayRadio": bool = false,
    Resume / resume / "resume": Option<Resume> = None,
}

/// Every setting, each from its row or its default.
///
/// Never fails: preferences are best-effort, and a database that cannot be
/// read is reported here and answered with the defaults rather than stopping
/// playback over a volume level.
pub async fn load(pool: &SqlitePool) -> Settings {
    let mut settings = Settings::default();

    let rows: Vec<(String, String)> = match sqlx::query_as("SELECT key, value FROM settings")
        .fetch_all(pool)
        .await
    {
        Ok(rows) => rows,
        Err(e) => {
            eprintln!("could not read settings, using defaults: {e}");
            return settings;
        }
    };

    for (key, text) in rows {
        let Ok(value) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if let Ok(setting) = Setting::decode(&key, value) {
            settings.apply(setting);
        }
    }
    settings
}

/// Persists one setting, replacing whatever it held.
pub async fn save(pool: &SqlitePool, setting: Setting) -> Result<(), String> {
    sqlx::query(
        "INSERT INTO settings (key, value) VALUES (?, ?)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
    )
    .bind(setting.key())
    .bind(setting.to_json())
    .execute(pool)
    .await
    .map_err(|e| format!("could not save setting \"{}\": {e}", setting.key()))?;
    Ok(())
}

/// What [`import_legacy`] did, for the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ImportReport {
    /// Rows written.
    pub imported: usize,
    /// Domain keys left alone: a value of the wrong type, or a row already set.
    pub skipped: usize,
    /// Keys that are not domain settings, presentation preferences included.
    pub ignored: usize,
    /// The import had already run; nothing was looked at.
    pub already_done: bool,
}

/// Copies domain settings out of the old `settings.json` store, once ever.
///
/// Only known keys with values of the right type are taken, and a key that
/// already has a row keeps it -- whatever the core holds is newer than the
/// file. The marker row is written in the same transaction as the values, so
/// a second call, or a crash halfway, cannot import twice.
pub async fn import_legacy(
    pool: &SqlitePool,
    entries: impl IntoIterator<Item = (String, Value)>,
) -> Result<ImportReport, String> {
    let failed = |e: sqlx::Error| format!("could not import legacy settings: {e}");
    let mut tx = pool.begin().await.map_err(failed)?;

    let done: Option<(i64,)> = sqlx::query_as("SELECT 1 FROM settings WHERE key = ?")
        .bind(LEGACY_IMPORTED)
        .fetch_optional(&mut *tx)
        .await
        .map_err(failed)?;
    if done.is_some() {
        return Ok(ImportReport { already_done: true, ..ImportReport::default() });
    }

    let mut report = ImportReport::default();
    for (key, value) in entries {
        let setting = match Setting::decode(&key, value) {
            Ok(setting) => setting,
            Err(Rejected::UnknownKey) => {
                report.ignored += 1;
                continue;
            }
            Err(Rejected::WrongType) => {
                report.skipped += 1;
                continue;
            }
        };
        // Re-encoded from the typed value, so the row holds what `save` would
        // have written rather than whatever spelling the file used.
        let written = sqlx::query("INSERT OR IGNORE INTO settings (key, value) VALUES (?, ?)")
            .bind(setting.key())
            .bind(setting.to_json())
            .execute(&mut *tx)
            .await
            .map_err(failed)?;
        if written.rows_affected() == 1 {
            report.imported += 1;
        } else {
            report.skipped += 1;
        }
    }

    sqlx::query("INSERT INTO settings (key, value) VALUES (?, 'true')")
        .bind(LEGACY_IMPORTED)
        .execute(&mut *tx)
        .await
        .map_err(failed)?;
    tx.commit().await.map_err(failed)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    async fn pool(name: &str) -> SqlitePool {
        let dir = std::env::temp_dir().join(format!("music-app-settings-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        crate::db::init(&dir).await.unwrap().pool
    }

    async fn put_raw(pool: &SqlitePool, key: &str, value: &str) {
        sqlx::query("INSERT INTO settings (key, value) VALUES (?, ?)")
            .bind(key)
            .bind(value)
            .execute(pool)
            .await
            .unwrap();
    }

    fn entries(pairs: Value) -> Vec<(String, Value)> {
        pairs.as_object().unwrap().clone().into_iter().collect()
    }

    #[test]
    fn keys_are_the_serialized_field_names() {
        let encoded = serde_json::to_value(Settings::default()).unwrap();
        let mut fields: Vec<_> = encoded.as_object().unwrap().keys().cloned().collect();
        let mut keys: Vec<_> = KEYS.iter().map(|key| key.to_string()).collect();
        fields.sort();
        keys.sort();
        assert_eq!(fields, keys);
    }

    #[test]
    fn defaults_match_the_frontend() {
        let defaults = Settings::default();
        assert_eq!(defaults.volume, 1.0);
        assert_eq!(defaults.repeat, RepeatMode::Off);
        assert_eq!(defaults.target_lufs, -14.0);
        assert!(defaults.gapless && defaults.trim_silence);
        assert_eq!(defaults.audio_cache_limit_bytes, 1024 * 1024 * 1024);
        assert_eq!(defaults.resume, None);
    }

    #[tokio::test]
    async fn an_empty_database_loads_the_defaults() {
        let pool = pool("empty").await;
        assert_eq!(load(&pool).await, Settings::default());
    }

    #[tokio::test]
    async fn saving_one_field_changes_only_that_field() {
        let pool = pool("save-one").await;
        save(&pool, Setting::Volume(0.25)).await.unwrap();
        save(&pool, Setting::Repeat(RepeatMode::One)).await.unwrap();
        // A second save replaces the first rather than failing on the key.
        save(&pool, Setting::Volume(0.5)).await.unwrap();

        let expected = Settings { volume: 0.5, repeat: RepeatMode::One, ..Settings::default() };
        assert_eq!(load(&pool).await, expected);
    }

    #[tokio::test]
    async fn a_corrupt_row_costs_only_its_own_field() {
        let pool = pool("corrupt").await;
        put_raw(&pool, "volume", "\"loud\"").await;
        put_raw(&pool, "gapless", "not json at all").await;
        put_raw(&pool, "muted", "true").await;
        put_raw(&pool, "somethingElse", "1").await;

        let expected = Settings { muted: true, ..Settings::default() };
        assert_eq!(load(&pool).await, expected);
    }

    #[tokio::test]
    async fn import_takes_valid_domain_values_and_nothing_else() {
        let pool = pool("import").await;
        let legacy = entries(json!({
            "volume": 0.4,
            "repeat": "all",
            "audioCacheLimitBytes": 2147483648u64,
            "equalizerGains": [1.5, -2, 0],
            "resume": { "trackId": 5, "positionSecs": 12.5 },
            "outputDevice": null,
            // Presentation and unknown keys.
            "librarySort": "title",
            "sidebarWidth": 240,
            "showWaveform": true,
            "whatever": 1,
            // Domain keys holding the wrong type.
            "muted": "yes",
            "gapless": null,
            "targetLufs": "-14",
        }));

        let report = import_legacy(&pool, legacy).await.unwrap();
        assert_eq!(
            report,
            ImportReport { imported: 6, skipped: 3, ignored: 4, already_done: false }
        );

        let expected = Settings {
            volume: 0.4,
            repeat: RepeatMode::All,
            audio_cache_limit_bytes: 2 * 1024 * 1024 * 1024,
            equalizer_gains: Some(vec![1.5, -2.0, 0.0]),
            resume: Some(Resume { track_id: 5, position_secs: 12.5 }),
            output_device: None,
            ..Settings::default()
        };
        assert_eq!(load(&pool).await, expected);
    }

    #[tokio::test]
    async fn import_never_overwrites_an_existing_row() {
        let pool = pool("import-existing").await;
        save(&pool, Setting::Volume(0.9)).await.unwrap();

        let report = import_legacy(&pool, entries(json!({ "volume": 0.1, "shuffle": true })))
            .await
            .unwrap();
        assert_eq!(report.imported, 1);
        assert_eq!(report.skipped, 1);

        let loaded = load(&pool).await;
        assert_eq!(loaded.volume, 0.9);
        assert!(loaded.shuffle);
    }

    #[tokio::test]
    async fn import_runs_once() {
        let pool = pool("import-once").await;
        import_legacy(&pool, entries(json!({ "shuffle": true }))).await.unwrap();

        let second = import_legacy(&pool, entries(json!({ "muted": true }))).await.unwrap();
        assert_eq!(second, ImportReport { already_done: true, ..ImportReport::default() });
        assert!(!load(&pool).await.muted);
    }

    #[tokio::test]
    async fn an_empty_import_still_counts_as_done() {
        let pool = pool("import-empty").await;
        import_legacy(&pool, Vec::new()).await.unwrap();

        let second = import_legacy(&pool, entries(json!({ "muted": true }))).await.unwrap();
        assert!(second.already_done);
        assert_eq!(load(&pool).await, Settings::default());
    }
}
