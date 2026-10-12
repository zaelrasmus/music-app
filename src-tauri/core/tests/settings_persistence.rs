//! The player saves its own settings, as it applied them.
//!
//! What gets saved is the coordinator's state after a command, not the value
//! the command carried: the volume is clamped, a volume change unmutes, the
//! ceiling and loudness target are bounded. Saving the raw request would
//! restore something the player never actually used.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use music_core::player::{
    self, PlayerCommand, PlayerEvents, PlayerProgress, PlayerStatus, QueueState, RepeatMode,
};
use music_core::preferences::Preferences;
use music_core::settings;
use sqlx::SqlitePool;

#[derive(Clone, Default)]
struct Recorder {
    states: Arc<Mutex<Vec<PlayerStatus>>>,
    queues: Arc<Mutex<usize>>,
}

impl PlayerEvents for Recorder {
    fn state(&self, status: PlayerStatus) {
        self.states.lock().unwrap().push(status);
    }
    fn progress(&self, _progress: PlayerProgress) {}
    fn error(&self, _message: String) {}
    fn caching(&self, _track_id: i64, _title: Option<String>) {}
    fn queue(&self, _queue: QueueState) {
        *self.queues.lock().unwrap() += 1;
    }
    fn ended(&self) {}
}

impl Recorder {
    fn state_count(&self) -> usize {
        self.states.lock().unwrap().len()
    }

    fn latest(&self) -> PlayerStatus {
        self.states.lock().unwrap().last().cloned().expect("a state was emitted")
    }

    fn queue_count(&self) -> usize {
        *self.queues.lock().unwrap()
    }

    /// Every handled command ends in one state emission, so this many states
    /// means this many commands have been applied.
    async fn wait_for_states(&self, count: usize) {
        for _ in 0..500 {
            if self.state_count() >= count {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("expected {count} state emissions, saw {}", self.state_count());
    }
}

async fn pool(name: &str) -> SqlitePool {
    let dir = std::env::temp_dir().join(format!("music-app-settings-persistence-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    music_core::db::init(&dir).await.unwrap().pool
}

fn ffmpeg() -> Option<std::path::PathBuf> {
    music_core::sidecar::staged_for_tests(music_core::sidecar::Tool::Ffmpeg)
}

async fn start(name: &str) -> (Recorder, player::PlayerHandle, Preferences, SqlitePool) {
    let pool = pool(name).await;
    let preferences = Preferences::load(pool.clone()).await;
    let recorder = Recorder::default();
    let handle = player::spawn_with_preferences(
        recorder.clone(),
        pool.clone(),
        ffmpeg(),
        None,
        None,
        Default::default(),
        preferences.clone(),
    );
    (recorder, handle, preferences, pool)
}

#[tokio::test]
async fn the_player_saves_what_it_applied_not_what_it_was_asked() {
    let (recorder, handle, preferences, pool) = start("applied").await;
    let bands = player::equalizer_bands().await.len();

    let commands = vec![
        PlayerCommand::SetMuted(true),
        // A volume change while muted unmutes; the saved state must too.
        PlayerCommand::SetVolume(0.4),
        PlayerCommand::SetVolumeCeiling(-500.0),
        PlayerCommand::SetTargetLufs(-100.0),
        PlayerCommand::SetRepeat(RepeatMode::All),
        PlayerCommand::SetShuffle(true),
        PlayerCommand::SetGapless(false),
        PlayerCommand::SetTrimSilence(false),
        PlayerCommand::SetNormalize(true),
        PlayerCommand::SetKeepAbandoned(true),
        PlayerCommand::SetEqualizerEnabled(true),
        PlayerCommand::SetEqualizerBands(vec![3.0; bands]),
    ];
    let count = commands.len();
    for command in commands {
        handle.send(command).unwrap();
    }
    recorder.wait_for_states(count).await;
    preferences.flush().await;

    let status = recorder.latest();
    let saved = settings::load(&pool).await;

    assert_eq!(saved.volume, 0.4);
    assert!(!saved.muted, "the volume change unmuted the player");
    assert_eq!(saved.muted, status.muted);
    // Clamped, and saved as clamped.
    assert_eq!(saved.volume_ceiling_db, status.volume_ceiling_db as f64);
    assert!(saved.volume_ceiling_db > -500.0);
    assert_eq!(saved.target_lufs, status.target_lufs as f64);
    assert!(saved.target_lufs > -100.0);
    assert_eq!(saved.repeat, RepeatMode::All);
    assert!(saved.shuffle);
    assert!(!saved.gapless);
    assert!(!saved.trim_silence);
    assert!(saved.normalize_loudness);
    assert!(saved.keep_abandoned);
    assert!(saved.equalizer_enabled);
    assert_eq!(saved.equalizer_gains, Some(vec![3.0; bands]));
}

#[tokio::test]
async fn the_chosen_output_device_is_saved_as_chosen() {
    let (recorder, handle, preferences, pool) = start("device").await;

    handle
        .send(PlayerCommand::SetOutputDevice(Some("A device that is not plugged in".into())))
        .unwrap();
    recorder.wait_for_states(1).await;
    preferences.flush().await;

    assert_eq!(
        settings::load(&pool).await.output_device.as_deref(),
        Some("A device that is not plugged in"),
        "the choice is kept even while the device is missing, so it applies again once it returns"
    );
}

#[tokio::test]
async fn a_command_that_is_not_a_setting_saves_nothing() {
    let (recorder, handle, preferences, pool) = start("nothing").await;

    handle.send(PlayerCommand::RequestQueueState).unwrap();
    handle.send(PlayerCommand::ClearQueue).unwrap();
    recorder.wait_for_states(2).await;
    preferences.flush().await;

    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM settings")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[tokio::test]
async fn asking_for_the_player_state_emits_it_and_nothing_else() {
    let (recorder, handle, _preferences, _pool) = start("request").await;

    handle.send(PlayerCommand::SetVolume(0.3)).unwrap();
    recorder.wait_for_states(1).await;
    let states = recorder.state_count();
    let queues = recorder.queue_count();

    handle.send(PlayerCommand::RequestPlayerState).unwrap();
    recorder.wait_for_states(states + 1).await;

    assert_eq!(recorder.latest().volume, 0.3);
    assert_eq!(recorder.queue_count(), queues, "the queue payload costs a query; not asked for");
}
