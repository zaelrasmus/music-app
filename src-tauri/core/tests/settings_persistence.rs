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
    progress: Arc<Mutex<Vec<f64>>>,
    errors: Arc<Mutex<Vec<String>>>,
}

impl PlayerEvents for Recorder {
    fn state(&self, status: PlayerStatus) {
        self.states.lock().unwrap().push(status);
    }
    fn progress(&self, progress: PlayerProgress) {
        self.progress.lock().unwrap().push(progress.position_secs);
    }
    fn error(&self, message: String) {
        self.errors.lock().unwrap().push(message);
    }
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

/// A silent PCM WAV, long enough that playback is still going when checked.
fn write_wav(path: &std::path::Path, millis: u32) {
    use std::io::Write;

    let samples = 44100 * millis / 1000;
    let data_len = samples * 2;
    let mut b = Vec::new();
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&44100u32.to_le_bytes());
    b.extend_from_slice(&88200u32.to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    b.extend_from_slice(&vec![0u8; data_len as usize]);
    std::fs::File::create(path).unwrap().write_all(&b).unwrap();
}

#[tokio::test]
async fn playing_saves_where_it_got_to() {
    let (recorder, handle, preferences, pool) = start("resume").await;
    let wav = std::env::temp_dir().join("music-app-settings-persistence-resume.wav");
    write_wav(&wav, 4000);
    let track: i64 = sqlx::query_scalar(
        "INSERT INTO tracks (source, title, local_path, state)          VALUES ('local', 'Tone', ?, 'present') RETURNING id",
    )
    .bind(wav.to_str().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();

    handle
        .send(PlayerCommand::PlayQueue { track_ids: vec![track], start_index: 0, context_name: None })
        .unwrap();

    for _ in 0..500 {
        if recorder.progress.lock().unwrap().iter().any(|&secs| secs > 0.0) {
            break;
        }
        if recorder.errors.lock().unwrap().iter().any(|e| e.contains("No audio output device")) {
            eprintln!("SKIP: no audio device on this machine");
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    preferences.flush().await;

    let resume = settings::load(&pool).await.resume.expect("a resume point was saved");
    assert_eq!(resume.track_id, track);
    assert!(resume.position_secs > 0.0, "a moment in, not the start");
}
