//! Equalizer curves the user saved under a name (migration 0032).
//!
//! They sit after the app's seven built-in presets, which are not stored: the
//! built-ins are the app's own list, drawn by the frontend. Only the names of
//! those are known here ([`BUILT_IN_NAMES`]), so a saved curve can never be
//! mistaken for one.
//!
//! Applying a preset is exactly what picking any curve does: every band goes
//! through [`player::set_equalizer_bands`], and the player saves the current
//! curve as it applied it. A preset is a starting point, not a link -- moving a
//! band afterwards, or deleting the preset that is on, leaves the curve where
//! it is, and it simply matches no preset any more.

use serde::Serialize;
use sqlx::{Row, SqliteConnection, SqlitePool};

use crate::equalizer::{BAND_COUNT, MAX_GAIN_DB};
use crate::player::{self, PlayerHandle};

/// A saved name never runs longer than a chip should. Counted in characters.
pub const NAME_MAX: usize = 24;

/// The built-in presets' names, as the frontend shows them
/// (`src/lib/equalizer.svelte.ts`, `PRESETS`). Keep the two in step: a saved
/// preset called "Rock" would sit beside the app's Rock and both would light
/// up on the same curve name.
pub const BUILT_IN_NAMES: [&str; 7] =
    ["Flat", "Bass boost", "Vocal", "Treble", "Loudness", "Electronic", "Rock"];

#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct EqPreset {
    pub id: i64,
    pub name: String,
    /// One gain per band in dB, low to high, the shape of `equalizerGains`.
    pub gains: Vec<f64>,
    /// Unix seconds.
    pub created_at: i64,
}

/// Uniqueness key for a preset name.
///
/// `to_lowercase` is Unicode-aware, so "CANCIÓN" and "canción" are one name.
/// SQLite's NOCASE collation would not: it folds ASCII only (as `tags.rs`).
fn name_key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// The name as stored and its key, or why it cannot be one.
fn clean_name(name: &str) -> Result<(String, String), String> {
    let display = name.trim();
    if display.is_empty() {
        return Err("A preset needs a name.".to_string());
    }
    if display.chars().count() > NAME_MAX {
        return Err(format!("A preset name can be at most {NAME_MAX} characters."));
    }
    let key = name_key(display);
    if let Some(built_in) = BUILT_IN_NAMES.iter().find(|built_in| name_key(built_in) == key) {
        return Err(format!("\"{built_in}\" is one of the app's presets; pick another name."));
    }
    Ok((display.to_string(), key))
}

/// One gain per band, each a number, held to the range as the live curve is,
/// and kept as the engine holds it (`f32`): a preset applied and read back
/// then matches itself exactly.
fn clean_gains(gains: &[f64]) -> Result<Vec<f64>, String> {
    if gains.len() != BAND_COUNT {
        return Err(format!(
            "A preset needs {BAND_COUNT} bands; this curve has {}.",
            gains.len()
        ));
    }
    if gains.iter().any(|gain| !gain.is_finite()) {
        return Err("A preset's gains must all be numbers.".to_string());
    }
    let max = MAX_GAIN_DB as f64;
    Ok(gains.iter().map(|gain| gain.clamp(-max, max) as f32 as f64).collect())
}

/// A stored row as a preset, or `None` when its curve no longer fits: text
/// that is not a list of numbers, or a band count other than the core's.
fn decode(id: i64, name: String, gains: &str, created_at: i64) -> Option<EqPreset> {
    let gains: Vec<f64> = serde_json::from_str(gains).ok()?;
    (gains.len() == BAND_COUNT).then_some(EqPreset { id, name, gains, created_at })
}

fn is_taken(e: &sqlx::Error) -> bool {
    e.as_database_error().is_some_and(|e| e.is_unique_violation())
}

fn taken(e: &sqlx::Error, display: &str) -> String {
    if is_taken(e) {
        format!("A preset called \"{display}\" already exists.")
    } else {
        e.to_string()
    }
}

/// Deletes the row holding `key` when its curve no longer fits, and says
/// whether it did. Such a row is not listed, so it must not keep the name
/// taken either: nothing shown would explain the refusal.
async fn free_unfit(conn: &mut SqliteConnection, key: &str) -> Result<bool, sqlx::Error> {
    let Some(row) =
        sqlx::query("SELECT id, name, gains, created_at FROM eq_presets WHERE name_key = ?")
            .bind(key)
            .fetch_optional(&mut *conn)
            .await?
    else {
        return Ok(false);
    };
    let id: i64 = row.get("id");
    if decode(id, row.get("name"), row.get("gains"), row.get("created_at")).is_some() {
        return Ok(false);
    }
    sqlx::query("DELETE FROM eq_presets WHERE id = ?").bind(id).execute(&mut *conn).await?;
    Ok(true)
}

async fn insert(
    conn: &mut SqliteConnection,
    display: &str,
    key: &str,
    encoded: &str,
) -> Result<(i64, i64), sqlx::Error> {
    sqlx::query_as(
        "INSERT INTO eq_presets (name, name_key, gains) VALUES (?, ?, ?)
         RETURNING id, created_at",
    )
    .bind(display)
    .bind(key)
    .bind(encoded)
    .fetch_one(conn)
    .await
}

async fn set_name(
    conn: &mut SqliteConnection,
    id: i64,
    display: &str,
    key: &str,
) -> Result<sqlx::sqlite::SqliteQueryResult, sqlx::Error> {
    sqlx::query("UPDATE eq_presets SET name = ?, name_key = ? WHERE id = ?")
        .bind(display)
        .bind(key)
        .bind(id)
        .execute(conn)
        .await
}

/// Every saved preset, oldest first, the order they were made in.
///
/// A row whose curve no longer fits is left out rather than failing the list:
/// one bad preset costs that preset, not the others.
pub async fn list(pool: &SqlitePool) -> Result<Vec<EqPreset>, String> {
    let rows = sqlx::query("SELECT id, name, gains, created_at FROM eq_presets ORDER BY id")
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            decode(row.get("id"), row.get("name"), row.get("gains"), row.get("created_at"))
        })
        .collect())
}

/// Saves `gains` under a new name. A name already saved, whatever its case,
/// is refused rather than overwritten: the user renames or deletes the old
/// one on purpose. Only a row that no longer fits, and so is not listed, gives
/// its name up.
pub async fn save(pool: &SqlitePool, name: &str, gains: &[f64]) -> Result<EqPreset, String> {
    let (display, key) = clean_name(name)?;
    let gains = clean_gains(gains)?;
    // Plain data, so encoding cannot fail.
    let encoded = serde_json::to_string(&gains).expect("gains encode as JSON");

    // The UNIQUE key decides, so two saves racing cannot both win. A refused
    // statement leaves the transaction open, so an unfit row can still go.
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    let (id, created_at) = match insert(&mut tx, &display, &key, &encoded).await {
        Err(e) if is_taken(&e) && free_unfit(&mut tx, &key).await.map_err(|e| e.to_string())? => {
            insert(&mut tx, &display, &key, &encoded).await
        }
        inserted => inserted,
    }
    .map_err(|e| taken(&e, &display))?;
    tx.commit().await.map_err(|e| e.to_string())?;

    Ok(EqPreset { id, name: display, gains, created_at })
}

/// Renames a preset; its curve is untouched. Changing only the casing of its
/// own name is allowed. A refusal keeps the old name; a row that no longer
/// fits gives its name up, as on [`save`].
pub async fn rename(pool: &SqlitePool, id: i64, name: &str) -> Result<EqPreset, String> {
    let (display, key) = clean_name(name)?;
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    let outcome = match set_name(&mut tx, id, &display, &key).await {
        Err(e) if is_taken(&e) && free_unfit(&mut tx, &key).await.map_err(|e| e.to_string())? => {
            set_name(&mut tx, id, &display, &key).await
        }
        updated => updated,
    }
    .map_err(|e| taken(&e, &display))?;
    if outcome.rows_affected() == 0 {
        return Err("That preset no longer exists.".to_string());
    }
    tx.commit().await.map_err(|e| e.to_string())?;
    load(pool, id).await
}

/// Deletes a preset. The current curve stays as it is, even when it is this
/// preset's. Deleting one already gone is not an error: it is gone either way.
pub async fn delete(pool: &SqlitePool, id: i64) -> Result<(), String> {
    sqlx::query("DELETE FROM eq_presets WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Sets the current curve to a preset's, as picking any curve does, and
/// answers with the preset so the caller can draw the curve it set.
pub async fn apply(pool: &SqlitePool, player: &PlayerHandle, id: i64) -> Result<EqPreset, String> {
    let preset = load(pool, id).await?;
    let bands = preset.gains.iter().map(|&gain| gain as f32).collect();
    player::set_equalizer_bands(player, bands).await?;
    Ok(preset)
}

async fn load(pool: &SqlitePool, id: i64) -> Result<EqPreset, String> {
    let row = sqlx::query("SELECT id, name, gains, created_at FROM eq_presets WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "That preset no longer exists.".to_string())?;
    decode(row.get("id"), row.get("name"), row.get("gains"), row.get("created_at"))
        .ok_or_else(|| "That preset's curve no longer fits this equalizer.".to_string())
}
