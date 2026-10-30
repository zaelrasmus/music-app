//! The visualizer feed's delivery: one loop, on its own thread, that reads
//! frames from the core and pushes them down the channel of the window that
//! asked for them.
//!
//! At most one loop runs. Each start takes a new generation number and every
//! loop checks it on each tick, so a second start retires the first without
//! waiting for it, and a stop retires whatever is running. The tap itself is
//! switched on and off only under the same lock that moves the generation,
//! so a loop that dies of a closed channel cannot turn the tap off underneath
//! the one that replaced it.
//!
//! Nothing here touches the audio engine beyond the feed's own atomics: the
//! analysis runs on this thread, and the lock is the shell's, never one the
//! engine takes.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use music_core::visualizer::{Analyser, VisualizerFeed, VisualizerFrame};

/// About thirty frames a second: what the meter ballistics were tuned for,
/// and as fast as a drawing redrawn at display rate needs new numbers.
pub const FRAME_INTERVAL: Duration = Duration::from_millis(33);

/// Where frames come from. The core's feed in the app; a fake in tests.
pub trait Feed: Clone + Send + 'static {
    /// The reader's own state, made on the loop's thread and kept there.
    type Analyser;

    fn analyser(&self) -> Self::Analyser;
    fn set_enabled(&self, on: bool);
    fn frame(&self, analyser: &mut Self::Analyser, elapsed: Duration) -> VisualizerFrame;
}

impl Feed for VisualizerFeed {
    type Analyser = Analyser;

    fn analyser(&self) -> Analyser {
        Analyser::new()
    }

    fn set_enabled(&self, on: bool) {
        VisualizerFeed::set_enabled(self, on);
    }

    fn frame(&self, analyser: &mut Analyser, elapsed: Duration) -> VisualizerFrame {
        VisualizerFeed::frame(self, analyser, elapsed)
    }
}

/// Where frames go. A failed send means nobody is listening any more.
pub trait FrameSink: Send + 'static {
    fn send(&self, frame: VisualizerFrame) -> Result<(), String>;
}

impl FrameSink for tauri::ipc::Channel<VisualizerFrame> {
    fn send(&self, frame: VisualizerFrame) -> Result<(), String> {
        tauri::ipc::Channel::send(self, frame).map_err(|e| e.to_string())
    }
}

/// The one running loop, if any. Managed state; clones are not needed.
pub struct VisualizerSession<F: Feed = VisualizerFeed> {
    feed: F,
    /// Bumped by every start and stop. A loop runs while it still holds the
    /// number it was started with.
    generation: Arc<Mutex<u64>>,
    interval: Duration,
}

impl<F: Feed> VisualizerSession<F> {
    pub fn new(feed: F) -> Self {
        Self::with_interval(feed, FRAME_INTERVAL)
    }

    pub fn with_interval(feed: F, interval: Duration) -> Self {
        Self {
            feed,
            generation: Arc::new(Mutex::new(0)),
            interval,
        }
    }

    /// Turns the tap on and starts pushing frames into `sink`, retiring any
    /// loop already running.
    pub fn start(&self, sink: impl FrameSink) -> Result<(), String> {
        let mut current = lock(&self.generation);
        *current += 1;
        let generation = *current;
        self.feed.set_enabled(true);

        let (feed, shared, interval) = (self.feed.clone(), self.generation.clone(), self.interval);
        let spawned = thread::Builder::new()
            .name("visualizer".into())
            .spawn(move || run(feed, sink, shared, generation, interval));
        if let Err(e) = spawned {
            *current += 1;
            self.feed.set_enabled(false);
            return Err(format!("could not start the visualizer: {e}"));
        }
        Ok(())
    }

    /// Retires the running loop, if any, and turns the tap off.
    ///
    /// The loop notices on its next tick, so it may send one more frame; it
    /// never waits for that here.
    pub fn stop(&self) {
        let mut current = lock(&self.generation);
        *current += 1;
        self.feed.set_enabled(false);
    }
}

/// One loop: a frame every `interval` while `generation` is still current.
///
/// Paced against a fixed schedule rather than by sleeping a whole interval
/// after each frame, so the analysis time does not slow the rate down. A tick
/// missed by more than an interval is skipped rather than caught up in a burst.
fn run<F: Feed>(
    feed: F,
    sink: impl FrameSink,
    shared: Arc<Mutex<u64>>,
    generation: u64,
    interval: Duration,
) {
    let mut analyser = feed.analyser();
    let mut last = Instant::now();
    let mut next = last;

    loop {
        if *lock(&shared) != generation {
            // Replaced or stopped: whoever moved the number owns the tap now.
            return;
        }

        let now = Instant::now();
        let frame = feed.frame(&mut analyser, now - last);
        last = now;

        if sink.send(frame).is_err() {
            // The window is gone. Turn the tap off unless a newer loop has
            // taken it over in the meantime.
            let current = lock(&shared);
            if *current == generation {
                feed.set_enabled(false);
            }
            return;
        }

        next += interval;
        let now = Instant::now();
        if next < now {
            next = now;
        }
        thread::sleep(next - now);
    }
}

fn lock(generation: &Mutex<u64>) -> MutexGuard<'_, u64> {
    // A panic elsewhere cannot leave a counter half-written.
    generation.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};

    const WAIT: Duration = Duration::from_secs(2);

    #[derive(Clone, Default)]
    struct FakeFeed {
        enabled: Arc<AtomicBool>,
    }

    impl FakeFeed {
        fn is_enabled(&self) -> bool {
            self.enabled.load(Ordering::SeqCst)
        }
    }

    impl Feed for FakeFeed {
        type Analyser = ();

        fn analyser(&self) {}

        fn set_enabled(&self, on: bool) {
            self.enabled.store(on, Ordering::SeqCst);
        }

        fn frame(&self, _: &mut (), _: Duration) -> VisualizerFrame {
            VisualizerFrame::default()
        }
    }

    /// Passes frames on to the test. Dropped, as every sink is, when its loop
    /// ends, which the receiver sees as a disconnect.
    struct Probe(Sender<VisualizerFrame>);

    impl FrameSink for Probe {
        fn send(&self, frame: VisualizerFrame) -> Result<(), String> {
            self.0.send(frame).map_err(|e| e.to_string())
        }
    }

    /// A window that closes after its first frame: every later send fails.
    struct Closes(Sender<VisualizerFrame>, AtomicBool);

    impl Closes {
        fn new(tx: Sender<VisualizerFrame>) -> Self {
            Self(tx, AtomicBool::new(false))
        }
    }

    impl FrameSink for Closes {
        fn send(&self, frame: VisualizerFrame) -> Result<(), String> {
            if self.1.swap(true, Ordering::SeqCst) {
                return Err("the webview is gone".into());
            }
            self.0.send(frame).map_err(|e| e.to_string())
        }
    }

    fn session() -> (VisualizerSession<FakeFeed>, FakeFeed) {
        let feed = FakeFeed::default();
        (VisualizerSession::with_interval(feed.clone(), Duration::from_millis(5)), feed)
    }

    /// Waits for the loop holding `rx`'s sender to end, draining any frames
    /// it sent on the way.
    fn ended(rx: &Receiver<VisualizerFrame>) -> bool {
        let deadline = Instant::now() + WAIT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match rx.recv_timeout(left) {
                Ok(_) => continue,
                Err(RecvTimeoutError::Disconnected) => return true,
                Err(RecvTimeoutError::Timeout) => return false,
            }
        }
    }

    #[test]
    fn start_turns_the_tap_on_and_stop_turns_it_off() {
        let (session, feed) = session();
        let (tx, rx) = mpsc::channel();

        session.start(Probe(tx)).unwrap();
        assert!(feed.is_enabled(), "start turns the tap on");
        assert!(rx.recv_timeout(WAIT).is_ok(), "frames arrive");

        session.stop();
        assert!(!feed.is_enabled(), "stop turns the tap off");
        assert!(ended(&rx), "stop ends the loop");
    }

    #[test]
    fn a_second_start_ends_the_first_loop() {
        let (session, feed) = session();
        let (first_tx, first) = mpsc::channel();
        let (second_tx, second) = mpsc::channel();

        session.start(Probe(first_tx)).unwrap();
        assert!(first.recv_timeout(WAIT).is_ok(), "the first loop runs");

        session.start(Probe(second_tx)).unwrap();
        assert!(ended(&first), "the first loop ends");
        assert!(second.recv_timeout(WAIT).is_ok(), "the second loop runs");
        assert!(feed.is_enabled(), "the retired loop leaves the tap to the new one");

        session.stop();
        assert!(ended(&second));
        assert!(!feed.is_enabled());
    }

    #[test]
    fn a_failing_send_ends_the_loop_and_turns_the_tap_off() {
        let (session, feed) = session();
        let (tx, rx) = mpsc::channel();

        session.start(Closes::new(tx)).unwrap();
        assert!(rx.recv_timeout(WAIT).is_ok(), "the window got a frame");
        assert!(ended(&rx), "a closed channel ends the loop");
        assert!(!feed.is_enabled(), "and nobody is left to want the tap");
    }

    #[test]
    fn a_closed_channel_from_a_retired_loop_leaves_the_new_one_alone() {
        let (session, feed) = session();
        let (closed_tx, closed) = mpsc::channel();
        let (tx, rx) = mpsc::channel();

        // Started and replaced before its first send can fail.
        session.start(Closes::new(closed_tx)).unwrap();
        session.start(Probe(tx)).unwrap();

        assert!(ended(&closed));
        assert!(rx.recv_timeout(WAIT).is_ok(), "the new loop runs");
        // Long enough for the old loop to have tried and failed, had it run.
        thread::sleep(Duration::from_millis(50));
        assert!(feed.is_enabled(), "the tap stays on for the loop that wants it");
        assert!(rx.recv_timeout(WAIT).is_ok(), "and frames keep coming");

        session.stop();
        assert!(ended(&rx));
    }
}
