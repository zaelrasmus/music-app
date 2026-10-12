//! The live copy of the domain settings, and the one place that saves them.
//!
//! Readers want the current answer without touching the database, and
//! writers -- the player's coordinator on every volume drag among them --
//! must not wait on SQLite. So the settings are held in memory, a change
//! lands there at once, and the save is handed to one background task.
//!
//! One task rather than a spawn per save, because order matters: two quick
//! changes to the same setting must reach the table in the order they were
//! made, or the older value wins after a restart. A channel with a single
//! reader gives that for free.
//!
//! A value equal to the one held is not written at all. The frontend still
//! resends every setting at launch, and the coordinator persists after every
//! command it applies; neither should turn into a row rewrite.

use std::sync::{Arc, Mutex};

use sqlx::SqlitePool;
use tokio::sync::{mpsc, oneshot};

use crate::settings::{self, Setting, Settings};

enum Write {
    Save(Setting),
    /// Answered once every save queued before it has been attempted.
    Flush(oneshot::Sender<()>),
}

/// Drops every save that a later save of the same setting makes pointless.
///
/// Only within the stretch between two flushes: a flush promises that what
/// came before it has been saved, so a value from before one cannot be
/// replaced by a value from after it.
fn coalesce(batch: Vec<Write>) -> Vec<Write> {
    let mut kept: Vec<Write> = Vec::with_capacity(batch.len());
    let mut since_flush = 0;
    for write in batch {
        if let Write::Save(setting) = &write {
            let key = setting.key();
            let stale = kept[since_flush..]
                .iter()
                .position(|earlier| matches!(earlier, Write::Save(s) if s.key() == key));
            if let Some(index) = stale {
                kept.remove(since_flush + index);
            }
        }
        let is_flush = matches!(write, Write::Flush(_));
        kept.push(write);
        if is_flush {
            since_flush = kept.len();
        }
    }
    kept
}

/// The domain settings, shared by every clone.
#[derive(Clone)]
pub struct Preferences {
    current: Arc<Mutex<Settings>>,
    writes: mpsc::UnboundedSender<Write>,
}

impl Preferences {
    /// Reads the saved settings and starts the writer.
    pub async fn load(pool: SqlitePool) -> Self {
        let current = Arc::new(Mutex::new(settings::load(&pool).await));
        let (writes, mut queue) = mpsc::unbounded_channel();

        // Ends when the last clone is dropped and the channel closes.
        crate::runtime::spawn(async move {
            let mut batch = Vec::new();
            // Takes everything queued at once, so a slider dragged across
            // fifty values while the last save ran costs one save, not fifty.
            while queue.recv_many(&mut batch, usize::MAX).await > 0 {
                for write in coalesce(std::mem::take(&mut batch)) {
                    match write {
                        Write::Save(setting) => {
                            if let Err(e) = settings::save(&pool, setting).await {
                                eprintln!("{e}");
                            }
                        }
                        Write::Flush(done) => {
                            let _ = done.send(());
                        }
                    }
                }
            }
        });

        Self { current, writes }
    }

    /// The settings as they are now, including changes not yet on disk.
    pub fn get(&self) -> Settings {
        self.lock().clone()
    }

    /// Changes one setting now and saves it in the background, unless it
    /// already held that value.
    pub fn set(&self, setting: Setting) {
        {
            let mut current = self.lock();
            let before = current.clone();
            current.apply(setting.clone());
            if *current == before {
                return;
            }
        }
        // Only fails once the writer has stopped, which means the process is
        // shutting down; the in-memory value is all anyone will read again.
        let _ = self.writes.send(Write::Save(setting));
    }

    /// Waits until every change made so far has been saved or has failed.
    pub async fn flush(&self) {
        let (done, wait) = oneshot::channel();
        if self.writes.send(Write::Flush(done)).is_ok() {
            let _ = wait.await;
        }
    }

    /// A panic while holding the lock leaves plain data behind, never a
    /// half-written invariant, so the value is still the best answer there is.
    fn lock(&self) -> std::sync::MutexGuard<'_, Settings> {
        self.current.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything on the core's runtime, which is where the writer task runs
    /// in the app too; a pool built on a short-lived test runtime would not
    /// outlive it.
    fn run<F: std::future::Future>(future: F) -> F::Output {
        crate::runtime::handle().block_on(future)
    }

    async fn pool(name: &str) -> SqlitePool {
        let dir = std::env::temp_dir().join(format!("music-app-preferences-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        crate::db::init(&dir).await.unwrap().pool
    }

    async fn rows(pool: &SqlitePool) -> i64 {
        sqlx::query_scalar("SELECT COUNT(*) FROM settings")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[test]
    fn a_change_is_visible_at_once_and_saved_after_a_flush() {
        run(async {
            let pool = pool("visible").await;
            let preferences = Preferences::load(pool.clone()).await;

            preferences.set(Setting::Volume(0.25));
            assert_eq!(preferences.get().volume, 0.25);

            preferences.flush().await;
            assert_eq!(settings::load(&pool).await.volume, 0.25);
        });
    }

    #[test]
    fn it_starts_from_what_was_saved() {
        run(async {
            let pool = pool("starts").await;
            settings::save(&pool, Setting::Shuffle(true)).await.unwrap();

            let preferences = Preferences::load(pool).await;
            assert!(preferences.get().shuffle);
            assert_eq!(preferences.get().volume, Settings::default().volume);
        });
    }

    #[test]
    fn an_unchanged_value_writes_nothing() {
        run(async {
            let pool = pool("unchanged").await;
            let preferences = Preferences::load(pool.clone()).await;

            preferences.set(Setting::Gapless(Settings::default().gapless));
            preferences.flush().await;
            assert_eq!(rows(&pool).await, 0);

            preferences.set(Setting::Gapless(false));
            preferences.set(Setting::Gapless(false));
            preferences.flush().await;
            assert_eq!(rows(&pool).await, 1);
        });
    }

    #[test]
    fn writes_land_in_the_order_they_were_made() {
        run(async {
            let pool = pool("order").await;
            let preferences = Preferences::load(pool.clone()).await;

            for step in 1..=50 {
                preferences.set(Setting::TargetLufs(-(step as f64)));
            }
            preferences.flush().await;
            assert_eq!(settings::load(&pool).await.target_lufs, -50.0);
        });
    }

    fn describe(batch: &[Write]) -> Vec<String> {
        batch
            .iter()
            .map(|write| match write {
                Write::Save(setting) => format!("{:?}", setting),
                Write::Flush(_) => "flush".into(),
            })
            .collect()
    }

    #[test]
    fn a_burst_of_changes_to_one_setting_is_saved_once() {
        let (first, _) = oneshot::channel();
        let batch = vec![
            Write::Save(Setting::Volume(0.1)),
            Write::Save(Setting::Muted(true)),
            Write::Save(Setting::Volume(0.2)),
            Write::Flush(first),
            Write::Save(Setting::Volume(0.3)),
            Write::Save(Setting::Volume(0.4)),
        ];

        assert_eq!(
            describe(&coalesce(batch)),
            [
                "Muted(true)",
                "Volume(0.2)",
                // Not merged across a flush: it promised that 0.2 was saved.
                "flush",
                "Volume(0.4)",
            ]
        );
    }

    #[test]
    fn clones_share_one_snapshot() {
        run(async {
            let preferences = Preferences::load(pool("clones").await).await;
            let other = preferences.clone();

            other.set(Setting::Muted(true));
            assert!(preferences.get().muted);
        });
    }
}
