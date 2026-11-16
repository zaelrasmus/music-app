//! Keeps the music going after a queue runs out.
//!
//! ## The shape of it, and the mistake it replaced
//!
//! A station is fetched while the last track is still playing, and then held.
//! Nothing is queued and nothing plays until the coordinator says the queue
//! ran out on its own -- `ended`, which fires only where a track finished
//! with nothing after it, and never on a deliberate stop.
//!
//! The first version put recommendations into the manual queue as soon as
//! nothing was scheduled behind the current track. That was wrong twice over:
//! the manual queue is checked before the context advances, so those tracks
//! played ahead of the rest of a playlist; and it survives a context change,
//! so a station prepared during one song jumped a whole playlist started
//! after it. So a station is never a queue entry. It becomes its own context,
//! replacing a playlist that has already finished -- which also means anything
//! queued by hand still plays first.
//!
//! ## Why it wraps the player's events
//!
//! It used to live in the webview, listening to the same events. Here it
//! wraps the sink the coordinator reports to, the way `NowPlaying` does: it
//! sees every queue change and every end before passing them on, and the
//! coordinator knows nothing about it. Every shell gets autoplay without
//! implementing it, and a shell that is not running -- a phone with its
//! screen off -- cannot be the reason the music stopped.

use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock};

use serde::Serialize;

use crate::events::{AppEvent, EventSink};
use crate::player::{
    PlayerCommand, PlayerEvents, PlayerHandle, PlayerProgress, PlayerStatus, QueueState, RepeatMode,
};
use crate::preferences::Preferences;
use crate::radio::Station;
use crate::settings::Setting;

/// Give up after this many stations in a row that add nothing new.
///
/// The failure this prevents is a quiet loop: a seed whose station is entirely
/// tracks already played returns nothing usable, and without a limit the app
/// would fetch it again at the end of every track -- four seconds of yt-dlp
/// at a time, forever.
pub const FRUITLESS_LIMIT: u32 = 3;

// --- when to get a station ready -----------------------------------------

/// Everything the decision depends on about the queue, and nothing else.
#[derive(Debug, Clone, Copy)]
pub struct QueueShape {
    /// Whether something is playing at all.
    pub has_current: bool,
    /// Manual queue length.
    pub manual: usize,
    /// Context rows the event carried.
    pub up_next: usize,
    /// Context rows it could not fit -- the two together are the remainder.
    pub context_remaining: usize,
}

impl QueueShape {
    fn of(queue: &QueueState) -> Self {
        Self {
            has_current: queue.current.is_some(),
            manual: queue.manual.len(),
            up_next: queue.up_next.len(),
            context_remaining: queue.context_remaining,
        }
    }
}

/// Everything the decision depends on about autoplay and the player.
#[derive(Debug, Clone, Copy)]
pub struct Conditions {
    pub enabled: bool,
    /// A fetch is already in flight.
    pub fetching: bool,
    pub repeat: RepeatMode,
    pub loop_queue: bool,
    /// A station already fetched and waiting for the queue to end.
    pub ready: bool,
    /// Consecutive stations that produced nothing new.
    pub fruitless: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Do nothing, and why.
    Wait(&'static str),
    /// Fetch a station now and hold it. Nothing plays yet: a fetch costs four
    /// to six seconds, and the moment it is needed is the moment the music
    /// would otherwise stop.
    Prefetch,
}

/// Whether to get a station ready for a queue in this state.
///
/// When to *play* one is not decided here: the coordinator says so with
/// `ended`. Deciding that from queue shape instead was the original mistake.
///
/// The order of the guards is the design:
///
/// 1. Off, already working, or already holding one -- nothing to do.
/// 2. Repeat or loop -- nothing, ever. Both mean the queue never ends, so it
///    will never ask for a station. Checked before the remainder because
///    under repeat the remainder can legitimately read zero: one track
///    repeating has nothing "upcoming" and still never ends.
/// 3. Nothing playing -- there is no seed to build a station around.
/// 4. Something is still scheduled -- the end is not near, so there is time.
/// 5. Too many empty stations in a row -- stop trying.
/// 6. Otherwise this is the last track. Fetch, and wait to be asked.
pub fn decide(queue: &QueueShape, now: &Conditions) -> Action {
    if !now.enabled {
        return Action::Wait("autoplay is off");
    }
    if now.fetching {
        return Action::Wait("a station is already being fetched");
    }
    if now.ready {
        return Action::Wait("a station is already waiting");
    }
    if now.repeat != RepeatMode::Off {
        return Action::Wait("the queue repeats");
    }
    if now.loop_queue {
        return Action::Wait("the queue is looping");
    }
    if !queue.has_current {
        return Action::Wait("nothing is playing");
    }
    if queue.manual + queue.up_next + queue.context_remaining > 0 {
        return Action::Wait("something is still to play");
    }
    if now.fruitless >= FRUITLESS_LIMIT {
        return Action::Wait("the last few stations returned nothing new");
    }
    Action::Prefetch
}

// --- where stations come from --------------------------------------------

pub type StationFuture = Pin<Box<dyn Future<Output = Result<Station, String>> + Send>>;

/// Builds a station around a track, leaving out the tracks in `exclude`.
///
/// A port because the real one asks providers over the network, filing what
/// it finds as saved rows; nothing about deciding when to ask should depend on
/// that.
pub trait StationSource: Send + Sync + 'static {
    fn station(&self, seed: i64, exclude: Vec<i64>) -> StationFuture;
}

/// The providers, through `radio::station_for`.
pub struct Providers {
    pub paths: crate::paths::AppPaths,
    pub pool: sqlx::SqlitePool,
}

impl StationSource for Providers {
    fn station(&self, seed: i64, exclude: Vec<i64>) -> StationFuture {
        let (paths, pool) = (self.paths.clone(), self.pool.clone());
        Box::pin(async move { crate::radio::station_for(&paths, &pool, seed, exclude).await })
    }
}

// --- what the settings panel shows ---------------------------------------

/// What autoplay is doing, for a settings panel to show.
#[derive(Debug, Clone, Default, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct RadioStatus {
    /// A station is being fetched right now.
    pub busy: bool,
    /// What the station in hand -- or playing -- was built around.
    pub seeded_by: Option<String>,
    /// Something worth telling the listener once, such as why there is nothing
    /// more to play. Present only on the report it happened in: a notice at
    /// the end of every track would be worse than the silence it explains.
    pub notice: Option<String>,
}

// --- the radio itself ----------------------------------------------------

#[derive(Default)]
struct State {
    /// A station fetched and waiting for the queue to end.
    ready: Vec<i64>,
    /// Every track this session's stations have offered: the exclusion list.
    /// Without it the same seed returns the same songs every time, and
    /// autoplay becomes a short loop.
    offered: HashSet<i64>,
    fruitless: u32,
    fetching: bool,
    /// The queue ran out while a fetch was in flight: play it when it lands.
    play_when_fetched: bool,
    /// The context the last queue report described, and the one the radio
    /// started. A context that is not ours means the listener put something
    /// else on -- a new session, so the exclusions go. Its own stations must
    /// not count as that, or each would forget the one before and repeat.
    context: Option<String>,
    ours: Option<String>,
    seeded_by: Option<String>,
    repeat: RepeatMode,
    loop_queue: bool,
    /// The last track that was current, to seed a station from once the queue
    /// has run out and nothing is current any more.
    last_track: Option<i64>,
}

impl State {
    /// Forgets the session: what was offered, what is held, what failed.
    fn reset(&mut self) {
        self.ready.clear();
        self.offered.clear();
        self.fruitless = 0;
        self.seeded_by = None;
        self.ours = None;
        self.play_when_fetched = false;
    }
}

struct Shared {
    source: Arc<dyn StationSource>,
    preferences: Preferences,
    events: Option<Arc<dyn EventSink>>,
    player: OnceLock<PlayerHandle>,
    state: Mutex<State>,
}

/// The autoplay controls, shared by the event wrapper and the shell.
#[derive(Clone)]
pub struct Radio(Arc<Shared>);

impl Radio {
    pub fn new(
        source: Arc<dyn StationSource>,
        preferences: Preferences,
        events: Option<Arc<dyn EventSink>>,
    ) -> Self {
        Self(Arc::new(Shared {
            source,
            preferences,
            events,
            player: OnceLock::new(),
            state: Mutex::new(State::default()),
        }))
    }

    /// Gives the radio the player to start stations on. Separate from `new`
    /// because the player is spawned with the radio already wrapped around
    /// its events.
    pub fn attach(&self, player: PlayerHandle) {
        let _ = self.0.player.set(player);
    }

    /// Wraps a player's event sink so the radio sees what it reports.
    pub fn wrap<E: PlayerEvents>(&self, inner: E) -> Autoplay<E> {
        Autoplay { inner, radio: self.clone() }
    }

    pub fn status(&self) -> RadioStatus {
        let state = self.lock();
        RadioStatus { busy: state.fetching, seeded_by: state.seeded_by.clone(), notice: None }
    }

    /// Turns autoplay on or off, and saves the choice.
    pub fn set_enabled(&self, enabled: bool) {
        self.0.preferences.set(Setting::AutoplayRadio(enabled));
        if enabled {
            // Turned on during the last track of a queue, it should get a
            // station ready now rather than miss this queue entirely: asking
            // for the queue makes the decision happen.
            self.send(PlayerCommand::RequestQueueState);
        } else {
            {
                let mut state = self.lock();
                state.ready.clear();
                state.seeded_by = None;
                state.fruitless = 0;
                state.play_when_fetched = false;
            }
            self.report(None);
        }
    }

    fn enabled(&self) -> bool {
        self.0.preferences.get().autoplay_radio
    }

    /// What the player state says about repeat, looping and the current track.
    pub fn observe(&self, repeat: RepeatMode, loop_queue: bool, track_id: Option<i64>) {
        let mut state = self.lock();
        state.repeat = repeat;
        state.loop_queue = loop_queue;
        if track_id.is_some() {
            state.last_track = track_id;
        }
    }

    /// The queue changed: maybe start a new session, maybe fetch a station.
    pub fn on_queue(&self, queue: &QueueState) {
        let enabled = self.enabled();
        let mut reset = false;
        let seed = {
            let mut state = self.lock();
            if queue.context_name != state.context {
                state.context = queue.context_name.clone();
                // Its own station is not somebody changing their mind.
                if queue.context_name != state.ours {
                    state.reset();
                    reset = true;
                }
            }

            let now = Conditions {
                enabled,
                fetching: state.fetching,
                repeat: state.repeat,
                loop_queue: state.loop_queue,
                ready: !state.ready.is_empty(),
                fruitless: state.fruitless,
            };
            match (decide(&QueueShape::of(queue), &now), &queue.current) {
                (Action::Prefetch, Some(current)) => {
                    // The track about to become history must never come back
                    // in its own station.
                    state.offered.insert(current.track_id);
                    state.fetching = true;
                    Some(current.track_id)
                }
                _ => None,
            }
        };

        if let Some(seed) = seed {
            self.fetch(seed);
        } else if reset {
            self.report(None);
        }
    }

    /// The queue ran out by itself. Play what was made ready.
    ///
    /// Fetching here as a fallback costs the silence the pre-fetch exists to
    /// avoid, and is still right: the alternative is doing nothing because a
    /// queue never had a "last track" moment.
    pub fn on_ended(&self) {
        if !self.enabled() {
            return;
        }
        let seed = {
            let mut state = self.lock();
            if state.repeat != RepeatMode::Off || state.loop_queue {
                return;
            }
            if !state.ready.is_empty() {
                None
            } else if state.fetching {
                // One fetch per moment: the one in flight plays when it lands.
                state.play_when_fetched = true;
                return;
            } else {
                let Some(seed) = state.last_track else {
                    return;
                };
                state.fetching = true;
                state.play_when_fetched = true;
                Some(seed)
            }
        };

        match seed {
            Some(seed) => self.fetch(seed),
            None => self.play(),
        }
    }

    /// Fetches a station in the background. The caller has set `fetching`.
    fn fetch(&self, seed: i64) {
        self.report(None);
        let radio = self.clone();
        let exclude: Vec<i64> = self.lock().offered.iter().copied().collect();
        let answer = self.0.source.station(seed, exclude);

        crate::runtime::spawn(async move {
            let outcome = answer.await;
            let (notice, play) = {
                let mut state = radio.lock();
                let mut notice = None;
                match outcome {
                    Ok(station) => {
                        let fresh: Vec<i64> = station
                            .track_ids
                            .into_iter()
                            .filter(|id| !state.offered.contains(id))
                            .collect();
                        state.offered.extend(&fresh);
                        if fresh.is_empty() {
                            state.fruitless += 1;
                        } else {
                            state.fruitless = 0;
                            state.ready = fresh;
                            state.seeded_by = Some(station.seeded_by);
                        }
                    }
                    Err(e) => {
                        // Counted, so a provider that is down -- or a local
                        // file that can seed nothing -- does not mean a fetch
                        // at the end of every single track.
                        state.fruitless += 1;
                        if state.fruitless == 1 {
                            notice = Some(format!("Nothing more to play: {e}"));
                        }
                    }
                }
                state.fetching = false;
                (notice, std::mem::take(&mut state.play_when_fetched))
            };
            radio.report(notice);
            if play {
                radio.play();
            }
        });
    }

    /// Starts the station in hand as its own context.
    fn play(&self) {
        let (station, name) = {
            let mut state = self.lock();
            let station = std::mem::take(&mut state.ready);
            if station.is_empty() {
                return;
            }
            let name = format!(
                "Radio · {}",
                state.seeded_by.as_deref().unwrap_or("what you were playing")
            );
            state.ours = Some(name.clone());
            state.context = Some(name.clone());
            (station, name)
        };
        // A context, not queue entries: it replaces a playlist that has
        // already finished, and leaves the manual queue to the listener.
        self.send(PlayerCommand::PlayQueueFrom {
            track_ids: station,
            start_index: 0,
            context_name: Some(name),
            source: crate::history::PlaySource::Radio,
        });
    }

    fn send(&self, command: PlayerCommand) {
        if let Some(player) = self.0.player.get() {
            let _ = player.send(command);
        }
    }

    fn report(&self, notice: Option<String>) {
        if let Some(events) = &self.0.events {
            let status = RadioStatus { notice, ..self.status() };
            events.emit(AppEvent::RadioStatus(status));
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// A player event sink with autoplay in front of it.
#[derive(Clone)]
pub struct Autoplay<E: PlayerEvents> {
    inner: E,
    radio: Radio,
}

impl<E: PlayerEvents> PlayerEvents for Autoplay<E> {
    fn state(&self, status: PlayerStatus) {
        self.radio.observe(status.repeat, status.loop_queue, status.track_id);
        self.inner.state(status);
    }

    fn progress(&self, progress: PlayerProgress) {
        self.inner.progress(progress);
    }

    fn error(&self, message: String) {
        self.inner.error(message);
    }

    fn caching(&self, track_id: i64, title: Option<String>) {
        self.inner.caching(track_id, title);
    }

    fn queue(&self, queue: QueueState) {
        self.radio.on_queue(&queue);
        self.inner.queue(queue);
    }

    fn ended(&self) {
        self.inner.ended();
        self.radio.on_ended();
    }

    fn played(&self) {
        self.inner.played();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{PlayerCommand, QueueEntry};
    use crate::radio::Station;
    use std::collections::VecDeque;
    use std::sync::Mutex as StdMutex;
    use std::time::Duration;
    use tokio::sync::mpsc;

    fn run<F: std::future::Future>(future: F) -> F::Output {
        crate::runtime::handle().block_on(future)
    }

    // --- decide --------------------------------------------------------

    fn shape(has_current: bool, scheduled: usize) -> QueueShape {
        QueueShape { has_current, manual: 0, up_next: scheduled, context_remaining: 0 }
    }

    fn ready_to_fetch() -> Conditions {
        Conditions {
            enabled: true,
            fetching: false,
            repeat: RepeatMode::Off,
            loop_queue: false,
            ready: false,
            fruitless: 0,
        }
    }

    #[test]
    fn the_last_track_of_a_queue_gets_a_station_ready() {
        assert_eq!(decide(&shape(true, 0), &ready_to_fetch()), Action::Prefetch);
    }

    #[test]
    fn nothing_is_fetched_while_anything_is_still_scheduled() {
        assert!(matches!(decide(&shape(true, 1), &ready_to_fetch()), Action::Wait(_)));
        let manual = QueueShape { has_current: true, manual: 1, up_next: 0, context_remaining: 0 };
        assert!(matches!(decide(&manual, &ready_to_fetch()), Action::Wait(_)));
        let hidden = QueueShape { has_current: true, manual: 0, up_next: 0, context_remaining: 3 };
        assert!(matches!(decide(&hidden, &ready_to_fetch()), Action::Wait(_)));
    }

    #[test]
    fn a_queue_that_never_ends_never_fetches() {
        for repeat in [RepeatMode::One, RepeatMode::All] {
            let now = Conditions { repeat, ..ready_to_fetch() };
            assert!(matches!(decide(&shape(true, 0), &now), Action::Wait(_)));
        }
        let looping = Conditions { loop_queue: true, ..ready_to_fetch() };
        assert!(matches!(decide(&shape(true, 0), &looping), Action::Wait(_)));
    }

    #[test]
    fn off_busy_holding_idle_or_fruitless_means_wait() {
        let cases = [
            Conditions { enabled: false, ..ready_to_fetch() },
            Conditions { fetching: true, ..ready_to_fetch() },
            Conditions { ready: true, ..ready_to_fetch() },
            Conditions { fruitless: FRUITLESS_LIMIT, ..ready_to_fetch() },
        ];
        for now in cases {
            assert!(matches!(decide(&shape(true, 0), &now), Action::Wait(_)), "{now:?}");
        }
        assert!(matches!(decide(&shape(false, 0), &ready_to_fetch()), Action::Wait(_)));
        let almost = Conditions { fruitless: FRUITLESS_LIMIT - 1, ..ready_to_fetch() };
        assert_eq!(decide(&shape(true, 0), &almost), Action::Prefetch);
    }

    // --- the radio, driven by hand -------------------------------------

    /// Answers with scripted stations and remembers what it was asked.
    #[derive(Default)]
    struct Script {
        answers: StdMutex<VecDeque<Result<Station, String>>>,
        asked: StdMutex<Vec<(i64, Vec<i64>)>>,
        /// When set, every answer waits for a permit: a fetch the test can
        /// hold in flight for as long as it needs.
        gate: Option<Arc<tokio::sync::Semaphore>>,
    }

    impl StationSource for Script {
        fn station(&self, seed: i64, exclude: Vec<i64>) -> StationFuture {
            self.asked.lock().unwrap().push((seed, exclude));
            let answer = self
                .answers
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_else(|| Ok(Station { track_ids: vec![], seeded_by: "nothing".into() }));
            let gate = self.gate.clone();
            Box::pin(async move {
                if let Some(gate) = gate {
                    gate.acquire().await.unwrap().forget();
                }
                answer
            })
        }
    }

    impl Script {
        fn answering(answers: Vec<Result<Station, String>>) -> Arc<Self> {
            Arc::new(Self { answers: StdMutex::new(answers.into()), ..Self::default() })
        }

        fn asked(&self) -> Vec<(i64, Vec<i64>)> {
            self.asked.lock().unwrap().clone()
        }
    }

    fn station(ids: &[i64], seed: &str) -> Result<Station, String> {
        Ok(Station { track_ids: ids.to_vec(), seeded_by: seed.into() })
    }

    #[derive(Default)]
    struct Statuses(StdMutex<Vec<RadioStatus>>);

    impl crate::events::EventSink for Statuses {
        fn emit(&self, event: crate::events::AppEvent) {
            if let crate::events::AppEvent::RadioStatus(status) = event {
                self.0.lock().unwrap().push(status);
            }
        }
    }

    struct Rig {
        radio: Radio,
        script: Arc<Script>,
        statuses: Arc<Statuses>,
        commands: mpsc::UnboundedReceiver<PlayerCommand>,
    }

    async fn rig(name: &str, enabled: bool, answers: Vec<Result<Station, String>>) -> Rig {
        rig_with(name, enabled, Script::answering(answers)).await
    }

    async fn rig_with(name: &str, enabled: bool, script: Arc<Script>) -> Rig {
        let dir = std::env::temp_dir().join(format!("music-app-autoplay-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let pool = crate::db::init(&dir).await.unwrap().pool;
        let preferences = Preferences::load(pool).await;
        preferences.set(Setting::AutoplayRadio(enabled));

        let statuses = Arc::new(Statuses::default());
        let radio = Radio::new(script.clone(), preferences, Some(statuses.clone()));
        let (tx, commands) = mpsc::unbounded_channel();
        radio.attach(PlayerHandle::from_sender(tx));
        Rig { radio, script, statuses, commands }
    }

    fn entry(track_id: i64) -> QueueEntry {
        QueueEntry {
            entry_id: None,
            track_id,
            title: format!("Track {track_id}"),
            artist: None,
            duration_secs: None,
            state: "saved".into(),
            source: "youtube".into(),
            cover_key: None,
            remote_thumbnail_url: None,
        }
    }

    /// Playing `current` from a context called `context`, with `after` still
    /// to come in it.
    fn queue(current: i64, after: &[i64], context: &str) -> QueueState {
        QueueState {
            current: Some(entry(current)),
            manual: vec![],
            up_next: after.iter().map(|&id| entry(id)).collect(),
            context_name: Some(context.into()),
            context_remaining: 0,
        }
    }

    async fn next_command(commands: &mut mpsc::UnboundedReceiver<PlayerCommand>) -> PlayerCommand {
        tokio::time::timeout(Duration::from_secs(2), commands.recv())
            .await
            .expect("a command was sent")
            .expect("the channel is open")
    }

    async fn settle() {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    fn played(command: PlayerCommand) -> (Vec<i64>, Option<String>) {
        match command {
            PlayerCommand::PlayQueueFrom { track_ids, start_index, context_name, source } => {
                assert_eq!(start_index, 0);
                assert_eq!(source, crate::history::PlaySource::Radio, "a station is logged as radio");
                (track_ids, context_name)
            }
            other => panic!("expected the station to start, got {other:?}"),
        }
    }

    #[test]
    fn the_station_is_fetched_early_and_played_as_its_own_context() {
        run(async {
            let mut rig = rig("plays", true, vec![station(&[20, 21], "Seed Song")]).await;

            rig.radio.observe(RepeatMode::Off, false, Some(10));
            rig.radio.on_queue(&queue(10, &[], "My playlist"));
            settle().await;
            assert_eq!(rig.script.asked(), vec![(10, vec![10])], "fetched while the last track plays");
            assert!(rig.commands.try_recv().is_err(), "held, not played");

            rig.radio.on_ended();
            let (ids, name) = played(next_command(&mut rig.commands).await);
            assert_eq!(ids, vec![20, 21]);
            assert_eq!(name.as_deref(), Some("Radio · Seed Song"));

            let last = rig.statuses.0.lock().unwrap().last().cloned().unwrap();
            assert!(!last.busy);
            assert_eq!(last.seeded_by.as_deref(), Some("Seed Song"));
        });
    }

    #[test]
    fn nothing_happens_while_autoplay_is_off() {
        run(async {
            let mut rig = rig("off", false, vec![station(&[20], "Seed")]).await;
            rig.radio.observe(RepeatMode::Off, false, Some(10));
            rig.radio.on_queue(&queue(10, &[], "My playlist"));
            rig.radio.on_ended();
            settle().await;
            assert!(rig.script.asked().is_empty());
            assert!(rig.commands.try_recv().is_err());
        });
    }

    #[test]
    fn a_repeating_queue_neither_fetches_nor_plays_a_station() {
        run(async {
            let mut rig = rig("repeat", true, vec![station(&[20], "Seed")]).await;
            rig.radio.observe(RepeatMode::All, false, Some(10));
            rig.radio.on_queue(&queue(10, &[], "My playlist"));
            rig.radio.on_ended();
            settle().await;
            assert!(rig.script.asked().is_empty());
            assert!(rig.commands.try_recv().is_err());
        });
    }

    #[test]
    fn each_station_leaves_out_what_the_ones_before_it_offered() {
        run(async {
            let mut rig = rig(
                "exclude",
                true,
                vec![station(&[20, 21], "First"), station(&[21, 30], "Second")],
            )
            .await;

            rig.radio.observe(RepeatMode::Off, false, Some(10));
            rig.radio.on_queue(&queue(10, &[], "My playlist"));
            settle().await;
            rig.radio.on_ended();
            let (_, name) = played(next_command(&mut rig.commands).await);

            // The station's own last track: not somebody changing their mind,
            // so what it offered stays excluded.
            rig.radio.observe(RepeatMode::Off, false, Some(21));
            rig.radio.on_queue(&queue(21, &[], name.as_deref().unwrap()));
            settle().await;
            let asked = rig.script.asked();
            assert_eq!(asked.len(), 2);
            let (seed, exclude) = &asked[1];
            assert_eq!(*seed, 21);
            for id in [10, 20, 21] {
                assert!(exclude.contains(&id), "{id} was offered before: {exclude:?}");
            }

            // 21 came back in the second station; only 30 is new.
            rig.radio.on_ended();
            let (ids, _) = played(next_command(&mut rig.commands).await);
            assert_eq!(ids, vec![30]);
        });
    }

    #[test]
    fn putting_something_else_on_starts_a_fresh_session() {
        run(async {
            let rig = rig("fresh", true, vec![station(&[20], "First"), station(&[40], "Other")]).await;

            rig.radio.observe(RepeatMode::Off, false, Some(10));
            rig.radio.on_queue(&queue(10, &[], "My playlist"));
            settle().await;

            rig.radio.observe(RepeatMode::Off, false, Some(50));
            rig.radio.on_queue(&queue(50, &[], "Another album"));
            settle().await;

            let asked = rig.script.asked();
            assert_eq!(asked.len(), 2, "the held station was dropped with the old session");
            assert_eq!(asked[1], (50, vec![50]), "nothing from before is excluded any more");
        });
    }

    #[test]
    fn a_track_ending_mid_fetch_plays_that_fetch_rather_than_starting_another() {
        run(async {
            let gate = Arc::new(tokio::sync::Semaphore::new(0));
            let script = Arc::new(Script {
                answers: StdMutex::new(vec![station(&[20], "Seed")].into()),
                gate: Some(gate.clone()),
                ..Script::default()
            });
            let mut rig = rig_with("mid-fetch", true, script).await;

            rig.radio.observe(RepeatMode::Off, false, Some(10));
            rig.radio.on_queue(&queue(10, &[], "My playlist"));
            // The fetch is held in flight while the queue runs out.
            rig.radio.on_ended();
            settle().await;
            assert!(rig.commands.try_recv().is_err(), "nothing to play yet");
            assert!(rig.radio.status().busy);

            gate.add_permits(1);
            let (ids, _) = played(next_command(&mut rig.commands).await);
            assert_eq!(ids, vec![20]);
            assert_eq!(rig.script.asked().len(), 1, "one fetch, not two");
        });
    }

    #[test]
    fn a_queue_that_ended_with_nothing_ready_still_gets_a_station() {
        run(async {
            let mut rig = rig("fallback", true, vec![station(&[20], "Seed")]).await;

            // No queue event ever marked a last track -- the fallback path.
            rig.radio.observe(RepeatMode::Off, false, Some(10));
            rig.radio.on_ended();

            let (ids, _) = played(next_command(&mut rig.commands).await);
            assert_eq!(ids, vec![20]);
            assert_eq!(rig.script.asked()[0].0, 10, "seeded by the track that just ended");
        });
    }

    #[test]
    fn a_failure_is_reported_once_and_counted_against_the_limit() {
        run(async {
            let rig = rig(
                "failure",
                true,
                vec![Err("provider down".into()), Err("provider down".into()), Err("provider down".into())],
            )
            .await;

            for attempt in 0..5 {
                rig.radio.observe(RepeatMode::Off, false, Some(10 + attempt));
                // Same context, so the session and its count carry on.
                rig.radio.on_queue(&queue(10 + attempt, &[], "My playlist"));
                settle().await;
            }

            assert_eq!(rig.script.asked().len(), FRUITLESS_LIMIT as usize, "gave up after the limit");
            let notices: Vec<_> = rig
                .statuses
                .0
                .lock()
                .unwrap()
                .iter()
                .filter_map(|status| status.notice.clone())
                .collect();
            assert_eq!(notices, vec!["Nothing more to play: provider down".to_string()]);
        });
    }

    #[test]
    fn turning_it_off_drops_the_station_in_hand() {
        run(async {
            let mut rig = rig("disable", true, vec![station(&[20], "Seed")]).await;

            rig.radio.observe(RepeatMode::Off, false, Some(10));
            rig.radio.on_queue(&queue(10, &[], "My playlist"));
            settle().await;

            rig.radio.set_enabled(false);
            rig.radio.on_ended();
            settle().await;
            assert!(rig.commands.try_recv().is_err());
            assert_eq!(rig.radio.status().seeded_by, None);
        });
    }

    #[test]
    fn turning_it_on_asks_for_the_queue_so_this_one_is_not_missed() {
        run(async {
            let mut rig = rig("enable", false, vec![]).await;
            rig.radio.set_enabled(true);
            assert!(matches!(next_command(&mut rig.commands).await, PlayerCommand::RequestQueueState));
        });
    }
}
