//! Autoplay through the real coordinator.
//!
//! The unit tests drive the radio by hand. What they cannot show is that the
//! coordinator actually reports through it -- that a real queue running out
//! of a real track reaches the radio, and that the station it starts is what
//! plays next.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use music_core::autoplay::{Radio, StationFuture, StationSource};
use music_core::player::{
    self, PlayerCommand, PlayerEvents, PlayerProgress, PlayerStatus, QueueState,
};
use music_core::preferences::Preferences;
use music_core::radio::Station;
use music_core::settings::Setting;

#[derive(Clone, Default)]
struct Recorder {
    queues: Arc<Mutex<Vec<QueueState>>>,
    errors: Arc<Mutex<Vec<String>>>,
}

impl PlayerEvents for Recorder {
    fn state(&self, _status: PlayerStatus) {}
    fn progress(&self, _progress: PlayerProgress) {}
    fn error(&self, message: String) {
        self.errors.lock().unwrap().push(message);
    }
    fn caching(&self, _track_id: i64, _title: Option<String>) {}
    fn queue(&self, queue: QueueState) {
        self.queues.lock().unwrap().push(queue);
    }
    fn ended(&self) {}
}

/// Always offers the same station, and counts how often it was asked.
struct Fixed {
    track_ids: Vec<i64>,
    asked: Arc<Mutex<usize>>,
}

impl StationSource for Fixed {
    fn station(&self, _seed: i64, _exclude: Vec<i64>) -> StationFuture {
        *self.asked.lock().unwrap() += 1;
        let station = Station { track_ids: self.track_ids.clone(), seeded_by: "Seed Song".into() };
        Box::pin(async move { Ok(station) })
    }
}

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

async fn track(pool: &sqlx::SqlitePool, dir: &std::path::Path, name: &str, millis: u32) -> i64 {
    let wav = dir.join(format!("{name}.wav"));
    write_wav(&wav, millis);
    sqlx::query_scalar(
        "INSERT INTO tracks (source, title, local_path, state) VALUES ('local', ?, ?, 'present') RETURNING id",
    )
    .bind(name)
    .bind(wav.to_str().unwrap())
    .fetch_one(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn when_a_playlist_runs_out_its_station_plays_next() {
    let dir = std::env::temp_dir().join("music-app-autoplay-e2e");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let pool = music_core::db::init(&dir).await.unwrap().pool;
    let last = track(&pool, &dir, "Last of the playlist", 400).await;
    let suggested = track(&pool, &dir, "Suggested", 3000).await;

    let preferences = Preferences::load(pool.clone()).await;
    preferences.set(Setting::AutoplayRadio(true));
    let asked = Arc::new(Mutex::new(0));
    let radio = Radio::new(
        Arc::new(Fixed { track_ids: vec![suggested], asked: asked.clone() }),
        preferences.clone(),
        None,
    );

    let recorder = Recorder::default();
    let handle = player::spawn_with_preferences(
        radio.wrap(recorder.clone()),
        pool.clone(),
        music_core::sidecar::staged_for_tests(music_core::sidecar::Tool::Ffmpeg),
        None,
        None,
        Default::default(),
        preferences,
    );
    radio.attach(handle.clone());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![last],
            start_index: 0,
            context_name: Some("My playlist".into()),
        })
        .unwrap();

    for _ in 0..500 {
        if recorder.errors.lock().unwrap().iter().any(|e| e.contains("No audio output device")) {
            eprintln!("SKIP: no audio device on this machine");
            return;
        }
        let on_air = recorder.queues.lock().unwrap().iter().any(|queue| {
            queue.context_name.as_deref() == Some("Radio · Seed Song")
                && queue.current.as_ref().map(|entry| entry.track_id) == Some(suggested)
        });
        if on_air {
            // Not exactly one: the station's only track is itself a last
            // track, so the radio goes on to look for the station after it --
            // and this source can only offer the same song again, which counts
            // against the limit rather than playing.
            let asked = *asked.lock().unwrap();
            assert!(
                (1..=music_core::autoplay::FRUITLESS_LIMIT as usize + 1).contains(&asked),
                "asked {asked} times"
            );
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!(
        "the station never started; asked {} time(s), contexts seen: {:?}",
        asked.lock().unwrap(),
        recorder
            .queues
            .lock()
            .unwrap()
            .iter()
            .map(|queue| queue.context_name.clone())
            .collect::<Vec<_>>()
    );
}

/// A station's play, heard to its end, is in the log as radio: the source the
/// radio sends with the station reaches the row the player writes.
#[tokio::test]
async fn a_station_play_is_logged_as_radio() {
    let dir = std::env::temp_dir().join("music-app-autoplay-log");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let pool = music_core::db::init(&dir).await.unwrap().pool;
    let last = track(&pool, &dir, "Last of the playlist", 400).await;
    // Short, so the station's play counts by reaching its end.
    let suggested = track(&pool, &dir, "Suggested", 1000).await;

    let preferences = Preferences::load(pool.clone()).await;
    preferences.set(Setting::AutoplayRadio(true));
    let radio = Radio::new(
        Arc::new(Fixed { track_ids: vec![suggested], asked: Arc::default() }),
        preferences.clone(),
        None,
    );

    let recorder = Recorder::default();
    let handle = player::spawn_with_preferences(
        radio.wrap(recorder.clone()),
        pool.clone(),
        music_core::sidecar::staged_for_tests(music_core::sidecar::Tool::Ffmpeg),
        None,
        None,
        Default::default(),
        preferences,
    );
    radio.attach(handle.clone());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![last],
            start_index: 0,
            context_name: Some("My playlist".into()),
        })
        .unwrap();

    let radio_plays = || async {
        sqlx::query_as::<_, (i64, String, Option<String>)>(
            "SELECT track_id, source, context_name FROM plays WHERE source = 'radio'",
        )
        .fetch_all(&pool)
        .await
        .unwrap()
    };
    for _ in 0..800 {
        if recorder.errors.lock().unwrap().iter().any(|e| e.contains("No audio output device")) {
            eprintln!("SKIP: no audio device on this machine");
            return;
        }
        let logged = radio_plays().await;
        if !logged.is_empty() {
            assert_eq!(logged, vec![(suggested, "radio".into(), Some("Radio · Seed Song".into()))]);
            eprintln!("RAN: a station play is logged as radio");
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let all: Vec<(i64, String)> = sqlx::query_as("SELECT track_id, source FROM plays")
        .fetch_all(&pool)
        .await
        .unwrap();
    panic!("the station's play was never logged as radio; logged: {all:?}");
}
