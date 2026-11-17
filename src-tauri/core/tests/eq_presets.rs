//! Equalizer curves saved under a name: save, list, rename, delete, apply.
//!
//! The rules live in the core so every shell keeps the same ones: a name is
//! trimmed, not empty, at most `NAME_MAX` characters, unique among the saved
//! presets whatever its case, and never a built-in preset's name; a curve has
//! exactly one gain per band.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use music_core::eq_presets::{self, NAME_MAX};
use music_core::player::{self, PlayerEvents, PlayerProgress, PlayerStatus, QueueState};
use music_core::preferences::Preferences;
use music_core::settings;
use sqlx::SqlitePool;

async fn pool(name: &str) -> SqlitePool {
    let dir = std::env::temp_dir().join(format!("music-app-eq-presets-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    music_core::db::init(&dir).await.unwrap().pool
}

/// The core's own count, so these follow it if it ever changes.
async fn bands() -> usize {
    player::equalizer_bands().await.len()
}

fn curve(count: usize, gain: f64) -> Vec<f64> {
    vec![gain; count]
}

#[tokio::test]
async fn a_saved_preset_is_listed_renamed_and_deleted() {
    let pool = pool("crud").await;
    let n = bands().await;
    assert!(eq_presets::list(&pool).await.unwrap().is_empty(), "none at first");

    let night = eq_presets::save(&pool, "  Night drive ", &curve(n, 1.5)).await.unwrap();
    assert_eq!(night.name, "Night drive", "the name is trimmed");
    assert_eq!(night.gains, curve(n, 1.5));
    let warm = eq_presets::save(&pool, "Warm", &curve(n, -2.0)).await.unwrap();

    let listed = eq_presets::list(&pool).await.unwrap();
    assert_eq!(listed, vec![night.clone(), warm.clone()], "in the order they were saved");

    let renamed = eq_presets::rename(&pool, night.id, " Late night ").await.unwrap();
    assert_eq!(renamed.name, "Late night");
    assert_eq!(renamed.id, night.id);
    assert_eq!(renamed.gains, night.gains, "a rename keeps the curve");
    // Only the casing: the preset's own name is not "taken".
    let recased = eq_presets::rename(&pool, night.id, "LATE NIGHT").await.unwrap();
    assert_eq!(recased.name, "LATE NIGHT");

    eq_presets::delete(&pool, warm.id).await.unwrap();
    let left = eq_presets::list(&pool).await.unwrap();
    assert_eq!(left.iter().map(|p| p.id).collect::<Vec<_>>(), vec![night.id]);
    // Deleting what is already gone is not an error: it is gone either way.
    eq_presets::delete(&pool, warm.id).await.unwrap();

    assert!(
        eq_presets::rename(&pool, warm.id, "Back").await.is_err(),
        "a deleted preset cannot be renamed"
    );
}

#[tokio::test]
async fn a_name_must_be_present_short_and_unique() {
    let pool = pool("names").await;
    let n = bands().await;
    let canción = eq_presets::save(&pool, "Canción", &curve(n, 1.0)).await.unwrap();

    assert!(eq_presets::save(&pool, "   ", &curve(n, 0.5)).await.is_err(), "an empty name");
    assert!(eq_presets::save(&pool, "", &curve(n, 0.5)).await.is_err(), "no name at all");

    let longest = "x".repeat(NAME_MAX);
    eq_presets::save(&pool, &longest, &curve(n, 0.5)).await.expect("exactly the maximum");
    let too_long = "y".repeat(NAME_MAX + 1);
    assert!(eq_presets::save(&pool, &too_long, &curve(n, 0.5)).await.is_err(), "one past it");
    // Counted in characters, not bytes: 24 accented letters are fine.
    eq_presets::save(&pool, &"é".repeat(NAME_MAX), &curve(n, 0.5)).await.expect("characters");

    // Case-insensitive beyond ASCII, as tags are.
    let taken = eq_presets::save(&pool, " CANCIÓN ", &curve(n, 2.0)).await.unwrap_err();
    assert!(taken.contains("already exists"), "refused as taken: {taken}");
    // A built-in's name is the app's, whatever the case.
    for name in ["Flat", "bass boost", "VOCAL", "Treble", "Loudness", "Electronic", " rock "] {
        assert!(
            eq_presets::save(&pool, name, &curve(n, 2.0)).await.is_err(),
            "\"{name}\" is a built-in preset"
        );
    }

    // The same rules on a rename, and a refusal keeps the old name.
    let other = eq_presets::save(&pool, "Other", &curve(n, 3.0)).await.unwrap();
    assert!(eq_presets::rename(&pool, other.id, "canción").await.is_err());
    assert!(eq_presets::rename(&pool, other.id, "Rock").await.is_err());
    assert!(eq_presets::rename(&pool, other.id, "  ").await.is_err());
    assert!(eq_presets::rename(&pool, other.id, &too_long).await.is_err());
    let names: Vec<String> = eq_presets::list(&pool).await.unwrap().into_iter().map(|p| p.name).collect();
    assert!(names.contains(&"Other".to_string()), "{names:?}");
    assert!(names.contains(&canción.name), "{names:?}");
    assert_eq!(names.len(), 4, "nothing refused was stored: {names:?}");
}

#[tokio::test]
async fn a_curve_needs_one_gain_per_band() {
    let pool = pool("bands").await;
    let n = bands().await;

    assert!(eq_presets::save(&pool, "Short", &vec![1.0; n - 1]).await.is_err());
    assert!(eq_presets::save(&pool, "Long", &vec![1.0; n + 1]).await.is_err());
    assert!(eq_presets::save(&pool, "None", &[]).await.is_err());
    let mut broken = curve(n, 1.0);
    broken[3] = f64::NAN;
    assert!(eq_presets::save(&pool, "Broken", &broken).await.is_err(), "not a number");
    assert!(eq_presets::list(&pool).await.unwrap().is_empty(), "nothing refused was stored");

    // Out of range is held to the range, as the live curve is.
    let mut loud = curve(n, 0.0);
    loud[0] = 40.0;
    loud[1] = -40.0;
    let held = eq_presets::save(&pool, "Loud", &loud).await.unwrap();
    assert_eq!(held.gains[0], 12.0);
    assert_eq!(held.gains[1], -12.0);
}

#[tokio::test]
async fn a_row_that_no_longer_fits_is_skipped_not_fatal() {
    let pool = pool("corrupt").await;
    let n = bands().await;
    let kept = eq_presets::save(&pool, "Kept", &curve(n, 1.0)).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO eq_presets (name, name_key, gains) VALUES ('Three', 'three', '[1.0, 2.0, 3.0]');
         INSERT INTO eq_presets (name, name_key, gains) VALUES ('Garbled', 'garbled', 'not json');",
    )
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(eq_presets::list(&pool).await.unwrap(), vec![kept]);
}

#[tokio::test]
async fn a_row_that_no_longer_fits_does_not_keep_its_name() {
    let pool = pool("unfit-name").await;
    let n = bands().await;
    sqlx::raw_sql(
        "INSERT INTO eq_presets (name, name_key, gains) VALUES ('Three', 'three', '[1.0, 2.0, 3.0]');
         INSERT INTO eq_presets (name, name_key, gains) VALUES ('Garbled', 'garbled', 'not json');",
    )
    .execute(&pool)
    .await
    .unwrap();

    // Neither is listed, so neither name may be refused as taken.
    let three = eq_presets::save(&pool, "THREE", &curve(n, 1.0)).await.expect("replaces the unfit row");
    assert_eq!(three.name, "THREE");
    let other = eq_presets::save(&pool, "Other", &curve(n, 2.0)).await.unwrap();
    let renamed = eq_presets::rename(&pool, other.id, "garbled").await.expect("replaces it too");
    assert_eq!(renamed.name, "garbled");
    assert_eq!(eq_presets::list(&pool).await.unwrap(), vec![three.clone(), renamed]);

    // A row that does fit still holds its name.
    let taken = eq_presets::save(&pool, "three", &curve(n, 3.0)).await.unwrap_err();
    assert!(taken.contains("already exists"), "{taken}");
    assert_eq!(eq_presets::list(&pool).await.unwrap()[0], three, "untouched");
}

#[tokio::test]
async fn gains_are_stored_as_the_engine_holds_them() {
    let pool = pool("f32").await;
    let n = bands().await;
    // 0.1 is not an f32: the engine plays 0.1f32, so that is what is kept.
    let saved = eq_presets::save(&pool, "Tenth", &curve(n, 0.1)).await.unwrap();
    assert_eq!(saved.gains, curve(n, 0.1f32 as f64));
    assert_eq!(eq_presets::list(&pool).await.unwrap(), vec![saved]);
}

#[derive(Clone, Default)]
struct Recorder {
    states: Arc<Mutex<usize>>,
}

impl PlayerEvents for Recorder {
    fn state(&self, _status: PlayerStatus) {
        *self.states.lock().unwrap() += 1;
    }
    fn progress(&self, _progress: PlayerProgress) {}
    fn error(&self, _message: String) {}
    fn caching(&self, _track_id: i64, _title: Option<String>) {}
    fn queue(&self, _queue: QueueState) {}
    fn ended(&self) {}
}

impl Recorder {
    async fn wait_for_states(&self, count: usize) {
        for _ in 0..500 {
            if *self.states.lock().unwrap() >= count {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("expected {count} state emissions");
    }
}

#[tokio::test]
async fn applying_a_preset_sets_the_curve_and_deleting_it_leaves_the_curve() {
    let pool = pool("apply").await;
    let n = bands().await;
    let preferences = Preferences::load(pool.clone()).await;
    let recorder = Recorder::default();
    let handle = player::spawn_with_preferences(
        recorder.clone(),
        pool.clone(),
        music_core::sidecar::staged_for_tests(music_core::sidecar::Tool::Ffmpeg),
        None,
        None,
        Default::default(),
        preferences.clone(),
    );

    let mut shape = curve(n, 0.0);
    shape[0] = 4.5;
    shape[9] = -3.0;
    // Not an f32: the preset holds what the engine will, so applied and read
    // back it still matches.
    shape[5] = 0.1;
    let preset = eq_presets::save(&pool, "Shape", &shape).await.unwrap();

    let applied = eq_presets::apply(&pool, &handle, preset.id).await.unwrap();
    assert_eq!(applied, preset, "apply answers with the preset it set");
    recorder.wait_for_states(1).await;
    preferences.flush().await;
    assert_eq!(
        settings::load(&pool).await.equalizer_gains,
        Some(preset.gains.clone()),
        "the current curve is the preset's, saved as picking any curve is"
    );

    // Deleting the preset that is on leaves the curve exactly where it is.
    eq_presets::delete(&pool, preset.id).await.unwrap();
    preferences.flush().await;
    assert_eq!(settings::load(&pool).await.equalizer_gains, Some(preset.gains));

    assert!(
        eq_presets::apply(&pool, &handle, preset.id).await.is_err(),
        "a deleted preset cannot be applied"
    );
}
