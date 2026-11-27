//! The two-tier queue, end to end through the real coordinator.
//!
//! `queue.rs` proves the priority rule in isolation. What it cannot prove is
//! that the coordinator actually *asks* — that both the Next command and the
//! engine's end-of-track report route through the same call, and that the
//! queue panel payload reflects what will really play. A wiring mistake there
//! is invisible to the unit tests and obvious to the user.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use music_core::player::{
    self, PlaybackState, PlayerCommand, PlayerEvents, PlayerProgress, PlayerStatus, QueueState,
};


/// The bundled ffmpeg, which local playback now requires.
///
/// Passing `None` used to be fine here: rodio decoded a plain WAV natively, so
/// a test that only played local files needed no sidecar at all. ffmpeg is now
/// the only decoder, so `None` means every track fails to load -- and the
/// failure is quiet, because the coordinator responds by skipping to the next
/// track, three times, and then halting. That looks exactly like a queue-order
/// bug rather than a missing binary.
fn ffmpeg() -> Option<std::path::PathBuf> {
    music_core::sidecar::staged_for_tests(music_core::sidecar::Tool::Ffmpeg)
}
#[derive(Default)]
struct Captured {
    progress: Mutex<Vec<f64>>,
    states: Mutex<Vec<PlayerStatus>>,
    errors: Mutex<Vec<String>>,
    queues: Mutex<Vec<QueueState>>,
    /// How many times the queue ran out on its own.
    ///
    /// Counted rather than flagged: "it ended" and "it ended twice" are
    /// different bugs, and a natural end that fires on every stop would show
    /// up here as a number climbing rather than as a boolean that was already
    /// true.
    ended: Mutex<usize>,
}

#[derive(Clone, Default)]
struct Recorder(Arc<Captured>);

impl PlayerEvents for Recorder {
    fn state(&self, status: PlayerStatus) {
        self.0.states.lock().unwrap().push(status);
    }

    fn progress(&self, progress: PlayerProgress) {
        self.0.progress.lock().unwrap().push(progress.position_secs);
    }

    fn error(&self, message: String) {
        self.0.errors.lock().unwrap().push(message);
    }

    fn caching(&self, _track_id: i64, _title: Option<String>) {}

    fn queue(&self, queue: QueueState) {
        self.0.queues.lock().unwrap().push(queue);
    }

    fn ended(&self) {
        *self.0.ended.lock().unwrap() += 1;
    }
}

impl Recorder {
    /// The order tracks actually became current, with repeats collapsed.
    fn played(&self) -> Vec<i64> {
        let mut order: Vec<i64> = Vec::new();
        for status in self.0.states.lock().unwrap().iter() {
            if let Some(id) = status.track_id {
                if order.last() != Some(&id) {
                    order.push(id);
                }
            }
        }
        order
    }

    /// The order tracks actually reached Playing, with repeats collapsed.
    ///
    /// Unlike [`Self::played`], a track that only ever showed Loading -- one
    /// that failed -- is not in it.
    fn sounded(&self) -> Vec<i64> {
        let mut order: Vec<i64> = Vec::new();
        for status in self.0.states.lock().unwrap().iter() {
            if status.state != PlaybackState::Playing {
                continue;
            }
            if let Some(id) = status.track_id {
                if order.last() != Some(&id) {
                    order.push(id);
                }
            }
        }
        order
    }

    fn progress(&self) -> Vec<f64> {
        self.0.progress.lock().unwrap().clone()
    }

    fn ended(&self) -> usize {
        *self.0.ended.lock().unwrap()
    }

    fn no_audio_device(&self) -> bool {
        self.0
            .errors
            .lock()
            .unwrap()
            .iter()
            .any(|e| e.contains("No audio output device"))
    }

    fn latest_queue(&self) -> QueueState {
        self.0
            .queues
            .lock()
            .unwrap()
            .last()
            .cloned()
            .expect("the coordinator emits a queue state after every command")
    }
}

/// A real PCM WAV of `millis`, short so a whole queue drains inside a test.
fn write_wav(path: &std::path::Path, millis: u32) {
    use std::io::Write;

    let samples = 44100 * millis / 1000;
    let data_len = samples * 2;
    let mut b = Vec::new();
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVE");
    b.extend_from_slice(b"fmt ");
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

/// Four playable local tracks named A..D, returned as ids in that order.
///
/// `millis` is per track. Tests that assert on *ordering* want them short
/// enough to drain quickly; tests that assert on a *snapshot* want them long
/// enough that nothing advances underneath the assertion.
async fn fixture(
    base: &std::path::Path,
    millis: u32,
) -> (music_core::db::Db, Vec<i64>) {
    let db = music_core::db::init(&base.join("data")).await.unwrap();

    let mut ids = Vec::new();
    for name in ["A", "B", "C", "D"] {
        let wav = base.join(format!("{name}.wav"));
        write_wav(&wav, millis);

        let id: i64 = sqlx::query_scalar(
            "INSERT INTO tracks (source, title, local_path, state) \
             VALUES ('local', ?, ?, 'present') RETURNING id",
        )
        .bind(name)
        .bind(wav.to_str().unwrap())
        .fetch_one(&db.pool)
        .await
        .unwrap();

        ids.push(id);
    }

    (db, ids)
}

#[tokio::test]
async fn a_queued_track_interrupts_the_context_then_the_context_resumes() {
    let base = std::env::temp_dir().join("music-app-two-tier-priority");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 400).await;
    let (a, b, c, d) = (ids[0], ids[1], ids[2], ids[3]);

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![a, b, c],
            start_index: 0,
            context_name: Some("Test context".into()),
        })
        .unwrap();

    // Queue D while A is playing. It must land between A and B.
    handle.send(PlayerCommand::AddToQueue(d)).unwrap();

    // Four 400ms tracks, plus up to a 200ms poll interval to notice each end.
    tokio::time::sleep(Duration::from_secs(5)).await;

    if recorder.no_audio_device() {
        eprintln!("SKIP: no audio device on this machine");
        return;
    }

    assert_eq!(
        recorder.played(),
        vec![a, d, b, c],
        "the queued track should play after A and before the rest of the context"
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

#[tokio::test]
async fn changing_context_keeps_the_queue_and_the_panel_shows_it() {
    let base = std::env::temp_dir().join("music-app-two-tier-context-change");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 3000).await;
    let (a, b, c, d) = (ids[0], ids[1], ids[2], ids[3]);

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![a, b],
            start_index: 0,
            context_name: Some("First".into()),
        })
        .unwrap();
    handle.send(PlayerCommand::AddToQueue(d)).unwrap();

    // The subtle one: switching playlists must not discard what the user
    // interposed.
    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![c],
            start_index: 0,
            context_name: Some("Second".into()),
        })
        .unwrap();

    tokio::time::sleep(Duration::from_millis(800)).await;

    let queue = recorder.latest_queue();

    assert_eq!(
        queue.manual.iter().map(|e| e.track_id).collect::<Vec<_>>(),
        vec![d],
        "the manual queue must survive a context change"
    );
    assert_eq!(
        queue.manual[0].title, "D",
        "the panel hydrates titles itself, so a just-saved track still shows"
    );
    assert!(
        queue.manual[0].entry_id.is_some(),
        "manual rows must be addressable, or removal targets the wrong one"
    );
    assert_eq!(queue.context_name.as_deref(), Some("Second"));

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

#[tokio::test]
async fn queueing_with_nothing_playing_starts_playback() {
    let base = std::env::temp_dir().join("music-app-two-tier-autostart");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 400).await;

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    // No context at all: nothing would ever pick this up without the
    // start-if-idle rule, and "Add to queue" would look broken on a fresh
    // launch.
    handle.send(PlayerCommand::AddToQueue(ids[0])).unwrap();

    tokio::time::sleep(Duration::from_millis(500)).await;

    if recorder.no_audio_device() {
        eprintln!("SKIP: no audio device on this machine");
        return;
    }

    assert_eq!(recorder.played(), vec![ids[0]]);

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// A missing file must not swallow the tracks queued behind it.
///
/// The skip-on-failure loop advances the queue itself, so if it stepped the
/// context directly it would consume the manual entry as collateral.
#[tokio::test]
async fn skipping_an_unplayable_track_still_honours_the_queue() {
    let base = std::env::temp_dir().join("music-app-two-tier-skip");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 1000).await;

    // Point A at a file that is not there, exactly as a deleted file would.
    let gone = base.join("gone.wav");
    sqlx::query("UPDATE tracks SET local_path = ? WHERE id = ?")
        .bind(gone.to_str().unwrap())
        .bind(ids[0])
        .execute(&db.pool)
        .await
        .unwrap();

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![ids[0], ids[1]],
            start_index: 0,
            context_name: None,
        })
        .unwrap();
    handle.send(PlayerCommand::AddToQueue(ids[3])).unwrap();

    tokio::time::sleep(Duration::from_secs(3)).await;

    if recorder.no_audio_device() {
        eprintln!("SKIP: no audio device on this machine");
        return;
    }

    let played = recorder.played();
    assert!(
        played.contains(&ids[3]),
        "the queued track was consumed while skipping a dead one: {played:?}"
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// A load that fails once is tried again before the track counts as dead.
///
/// The reported bug: an uncached song fails its first load for a transient
/// reason, the player skips it, and a second click plays it fine. Here the
/// file appears only after the first attempt has already failed, which is
/// that same transient failure without the network.
#[tokio::test]
async fn a_track_that_fails_once_is_tried_again_before_it_is_skipped() {
    let base = std::env::temp_dir().join("music-app-load-retry");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 1000).await;

    let late = base.join("late.wav");
    sqlx::query("UPDATE tracks SET local_path = ? WHERE id = ?")
        .bind(late.to_str().unwrap())
        .bind(ids[0])
        .execute(&db.pool)
        .await
        .unwrap();

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![ids[0], ids[1]],
            start_index: 0,
            context_name: None,
        })
        .unwrap();

    // After the first attempt has failed, well before the retry.
    tokio::time::sleep(Duration::from_millis(300)).await;
    write_wav(&late, 1000);
    tokio::time::sleep(Duration::from_millis(1500)).await;

    if recorder.no_audio_device() {
        eprintln!("SKIP: no audio device on this machine");
        return;
    }

    assert_eq!(
        recorder.sounded().first(),
        Some(&ids[0]),
        "the track was skipped on its first failure: {:?}",
        recorder.sounded()
    );
    assert!(
        recorder.0.errors.lock().unwrap().is_empty(),
        "a load that recovered still reported an error"
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// A track that fails its retry says so, by name, and the next one plays.
///
/// Silently moving on looked like the app deciding a song was inaccessible
/// for no reason. The user asked for the error first, then the skip.
#[tokio::test]
async fn a_track_that_fails_again_is_reported_by_name_then_skipped() {
    let base = std::env::temp_dir().join("music-app-load-reported");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 1000).await;

    sqlx::query("UPDATE tracks SET title = 'Gone Song', local_path = ? WHERE id = ?")
        .bind(base.join("gone.wav").to_str().unwrap())
        .bind(ids[0])
        .execute(&db.pool)
        .await
        .unwrap();

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![ids[0], ids[1]],
            start_index: 0,
            context_name: None,
        })
        .unwrap();

    tokio::time::sleep(Duration::from_millis(2000)).await;

    if recorder.no_audio_device() {
        eprintln!("SKIP: no audio device on this machine");
        return;
    }

    let errors = recorder.0.errors.lock().unwrap().clone();
    assert_eq!(errors.len(), 1, "expected exactly one error: {errors:?}");
    assert!(
        errors[0].contains("Gone Song"),
        "the error does not name the song: {errors:?}"
    );
    assert_eq!(
        recorder.sounded().first(),
        Some(&ids[1]),
        "the next song did not play after the error: {:?}",
        recorder.sounded()
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// Repeat-one re-decodes from the very start of the track.
///
/// This is what makes a seeked listen self-heal: only a decode that covers a
/// track from zero may write a cache copy, so a loop that restarted partway
/// would leave a looping track permanently uncacheable. It currently holds
/// because `on_finished` under repeat-one returns the same track and the
/// coordinator loads it with no resume offset -- both incidental-looking
/// details that this pins down.
#[tokio::test]
async fn a_repeated_track_starts_each_loop_from_the_beginning() {
    let base = std::env::temp_dir().join("music-app-repeat-from-zero");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 400).await;
    let track = ids[0];

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![track],
            start_index: 0,
            context_name: None,
        })
        .unwrap();
    handle
        .send(PlayerCommand::SetRepeat(
            music_core::player::RepeatMode::One,
        ))
        .unwrap();

    // Long enough for several loops of a 400ms clip.
    tokio::time::sleep(Duration::from_secs(3)).await;

    if recorder.no_audio_device() {
        eprintln!("SKIP: no audio device on this machine");
        return;
    }

    let positions = recorder.progress();
    eprintln!("positions across loops: {positions:?}");

    // Every loop must be seen starting at zero. If a loop resumed partway,
    // the run of positions would never return to the beginning.
    let restarts = positions.iter().filter(|p| **p == 0.0).count();
    assert!(
        restarts >= 2,
        "the track never restarted from zero, so loops are not fresh decodes \
         (got {positions:?})"
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// A media key must do what it says, not the opposite.
///
/// The system panel sends what it *wants* -- Play, or Pause -- rather than
/// "the other one". Wiring both to the toggle looks equivalent and is not: if
/// the panel and the player ever disagree about the current state, or the key
/// is pressed twice, a toggle does the reverse of what was asked. That is the
/// difference between a working media key and one that fights the flyout.
#[tokio::test]
async fn a_play_key_never_pauses_and_a_pause_key_never_plays() {
    let base = std::env::temp_dir().join("music-app-media-keys");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 2000).await;

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![ids[0]],
            start_index: 0,
            context_name: None,
        })
        .unwrap();
    // Generous: these tests share one audio device, so a run alongside the
    // others can take noticeably longer to reach Playing than a run alone.
    tokio::time::sleep(Duration::from_millis(1500)).await;

    if recorder.no_audio_device() {
        eprintln!("SKIP: no audio device on this machine");
        return;
    }

    let playing = |r: &Recorder| {
        matches!(
            r.0.states.lock().unwrap().last().map(|s| s.state),
            Some(PlaybackState::Playing)
        )
    };
    assert!(playing(&recorder), "the fixture should be playing by now");

    // Play while already playing: nothing should change. A toggle here would
    // pause the music, which is the bug this exists to prevent.
    handle.send(PlayerCommand::Resume).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        playing(&recorder),
        "a Play key pressed during playback paused the music",
    );

    handle.send(PlayerCommand::Pause).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!playing(&recorder), "a Pause key did not pause");

    // And again: still paused, not resumed.
    handle.send(PlayerCommand::Pause).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        !playing(&recorder),
        "a second Pause key press resumed playback",
    );

    handle.send(PlayerCommand::Resume).unwrap();
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(playing(&recorder), "a Play key did not resume");

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// A reading that arrives after the track has gone must not be applied.
///
/// The whole design turns on this. Sampling runs on a spawned task while the
/// song plays, so by the time it answers the listener may have skipped, or
/// stopped, or switched levelling off. Applying a gain measured for the
/// previous song is the one failure that would be plainly audible -- the next
/// track suddenly at the wrong level -- and it is invisible in any test that
/// only ever measures one track.
#[tokio::test]
async fn a_late_loudness_reading_is_not_applied_to_the_wrong_track() {
    let base = std::env::temp_dir().join("music-app-late-level");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 2000).await;

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![ids[0], ids[1]],
            start_index: 0,
            context_name: None,
        })
        .unwrap();
    tokio::time::sleep(Duration::from_millis(1500)).await;

    if recorder.no_audio_device() {
        eprintln!("SKIP: no audio device on this machine");
        return;
    }

    // Give the first track a reading it did not have, as the sampler would.
    // A deliberately extreme one, so a gain computed from it is unmistakable.
    sqlx::query(
        "UPDATE tracks SET loudness_lufs = -30.0, loudness_peak = -6.0, \
         loudness_at = datetime('now') WHERE id = ?",
    )
    .bind(ids[0])
    .execute(&db.pool)
    .await
    .unwrap();

    // Move on before anything could have applied it.
    handle.send(PlayerCommand::Next).unwrap();
    tokio::time::sleep(Duration::from_millis(1500)).await;

    let states = recorder.0.states.lock().unwrap().clone();
    let current = states.last().expect("a state should have been emitted");

    assert_eq!(
        current.track_id,
        Some(ids[1]),
        "the second track should be playing",
    );
    // The second track has no reading of its own, so it must be at unity --
    // not at whatever the first track's -30 LUFS would have asked for.
    assert!(
        current.track_gain_db.is_none_or(|g| g.abs() < 0.01),
        "the second track is playing at {:?} dB, which can only have come from \
         the first track's reading",
        current.track_gain_db,
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// The signal autoplay is built on: the queue ran out *by itself*.
///
/// Autoplay must start a station when a playlist finishes, and must not start
/// one because somebody pressed stop. "Playback stopped" cannot tell those
/// apart -- both leave the player halted with nothing loaded -- so the
/// coordinator says which, and this is what proves it says it in the right
/// place and only there.
///
/// Deliberately end-to-end: the whole point is that the event fires from the
/// real advance path, and a unit test of `on_finished` cannot see whether the
/// coordinator wired it up.
#[tokio::test]
async fn the_queue_says_when_it_ran_out_on_its_own() {
    let base = std::env::temp_dir().join("music-app-two-tier-ended");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 300).await;
    let (a, b) = (ids[0], ids[1]);

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![a, b],
            start_index: 0,
            context_name: Some("Test context".into()),
        })
        .unwrap();

    // Nothing yet: the queue still has somewhere to go.
    tokio::time::sleep(Duration::from_millis(150)).await;
    if recorder.no_audio_device() {
        eprintln!("SKIP: no audio device on this machine");
        return;
    }
    assert_eq!(recorder.ended(), 0, "announced an end while B was still to play");

    // Both 300ms tracks, plus the poll interval that notices each end.
    tokio::time::sleep(Duration::from_secs(3)).await;

    assert_eq!(recorder.played(), vec![a, b]);
    assert_eq!(
        recorder.ended(),
        1,
        "a queue that ran out should say so exactly once"
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// Next once the queue has run out plays the last track again, as Play does.
///
/// Without it, a media key or a notification's Next after the end does
/// nothing at all, which reads as the app having hung (odd/tasks/
/// android-app.md T12b, L5).
#[tokio::test]
async fn next_after_the_queue_ran_out_replays_the_last_track() {
    let base = std::env::temp_dir().join("music-app-two-tier-next-after-end");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 300).await;
    let (a, b) = (ids[0], ids[1]);

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![a, b],
            start_index: 0,
            context_name: Some("Test context".into()),
        })
        .unwrap();

    tokio::time::sleep(Duration::from_millis(150)).await;
    if recorder.no_audio_device() {
        eprintln!("SKIP: no audio device on this machine");
        return;
    }

    // Both 300ms tracks, plus the poll interval that notices each end.
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert_eq!(recorder.ended(), 1, "the queue should have run out first");
    let before = recorder.0.states.lock().unwrap().len();

    handle.send(PlayerCommand::Next).unwrap();
    tokio::time::sleep(Duration::from_millis(250)).await;

    let after: Vec<PlayerStatus> = recorder.0.states.lock().unwrap()[before..].to_vec();
    assert!(
        after
            .iter()
            .any(|s| s.track_id == Some(b) && matches!(s.state, PlaybackState::Playing)),
        "Next after the end should play the last track again, got {:?}",
        after.iter().map(|s| (s.track_id, s.state)).collect::<Vec<_>>(),
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// Pressing stop is not the queue running out.
///
/// The distinction the whole event exists for. If this ever fires, autoplay
/// would restart the music every time somebody deliberately stopped it --
/// which is the most annoying possible way for this feature to be wrong.
#[tokio::test]
async fn stopping_deliberately_is_not_the_queue_running_out() {
    let base = std::env::temp_dir().join("music-app-two-tier-stopped");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let (db, ids) = fixture(&base, 3000).await;
    let (a, b) = (ids[0], ids[1]);

    let recorder = Recorder::default();
    let handle = player::spawn(recorder.clone(), db.pool.clone(), ffmpeg(), None, None, Default::default());

    handle
        .send(PlayerCommand::PlayQueue {
            track_ids: vec![a, b],
            start_index: 0,
            context_name: Some("Test context".into()),
        })
        .unwrap();

    tokio::time::sleep(Duration::from_millis(400)).await;
    if recorder.no_audio_device() {
        eprintln!("SKIP: no audio device on this machine");
        return;
    }

    handle.send(PlayerCommand::Stop).unwrap();
    tokio::time::sleep(Duration::from_millis(600)).await;

    assert_eq!(
        recorder.ended(),
        0,
        "stopping was reported as the queue running out"
    );

    db.pool.close().await;
    let _ = std::fs::remove_dir_all(&base);
}
