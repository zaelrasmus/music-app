//! The audio feed behind the fullscreen visualizer: a tap on the playing audio
//! and the analysis that turns it into something a drawing can use.
//!
//! Two halves on two sides of a hard line. The *tap* runs on the audio
//! callback, where nothing may lock, allocate or wait: it stores each frame
//! into a fixed ring of atomics and moves a counter, and that is all. The
//! *analysis* runs wherever the reader runs, on demand -- window, FFT, bands,
//! meter ballistics -- and costs the callback nothing at all, because the
//! callback never knows it happened.
//!
//! The reader copies the newest window without coordinating with the writer.
//! A copy that races a write can mix a few frames from either side of it,
//! which a picture redrawn thirty times a second cannot show. Making the two
//! agree would mean the callback waiting on somebody, and that is the one
//! thing it may never do.
//!
//! Lives in the core rather than the shell so every front end draws from the
//! same numbers: the Tauri webview today, a native window later.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;

/// Points per analysis window, and so per FFT.
///
/// 2048 at 48 kHz is 43 ms of audio in 23 Hz bins: fine enough to separate a
/// bass line from a kick, short enough that a hit is on screen while it is
/// still being heard.
pub const WINDOW: usize = 2048;

/// Bands in a frame, low to high, log-spaced.
pub const BANDS: usize = 64;

/// Points in a frame's waveform, for the scope.
///
/// About one per pixel across the Sound tab's column (some 250-300 px), so
/// the line is smooth without a point the drawing would not show, and the
/// lab's scope drew this many. Each point is the mean of `WAVEFORM_STRIDE`
/// samples, so the trace spans 1024 samples, 21 ms at 48 kHz: two cycles of
/// a 100 Hz bass, twenty of a 1 kHz tone.
pub const WAVEFORM_POINTS: usize = 256;
const WAVEFORM_STRIDE: usize = 4;
const WAVEFORM_SPAN: usize = WAVEFORM_POINTS * WAVEFORM_STRIDE;

/// The waveform's resolution. A frame goes out as JSON, and a value rounded
/// to a thousandth prints in at most six characters instead of eleven, which
/// halves the waveform's share of each frame; a thousandth of half the
/// scope's height is far under a pixel.
const WAVEFORM_STEPS: f32 = 1000.0;

/// The trigger looks at a copy of the signal with what is above this cut
/// away: a real scope's HF-reject coupling. The fast parts riding on a slow
/// wave -- hats, hiss, a bright synth -- cross zero going up near the slow
/// wave's falling edge too, and a trigger on the raw signal flips between
/// the slow wave's two edges from frame to frame.
const TRIGGER_CUTOFF_HZ: f32 = 500.0;

/// How far below zero, as a share of the trigger copy's peak, it must go
/// before a rising crossing counts: a real scope's hysteresis, so what is
/// left of the fast parts after the cut cannot re-trigger either.
const TRIGGER_HYSTERESIS: f32 = 0.2;

/// Frames the ring holds. Twice the window, so the copy being read is never
/// the part being written unless the reader stalls for a whole window.
const CAPACITY: usize = WINDOW * 2;
const MASK: usize = CAPACITY - 1;

/// The span the bands cover, in hertz.
///
/// Below 30 Hz is felt rather than heard and mostly rumble; above 16 kHz is
/// where lossy encoders cut, so a band there would sit empty on most tracks.
const LOWEST_HZ: f32 = 30.0;
const HIGHEST_HZ: f32 = 16_000.0;

/// What counts as bass, for the `bass` average.
///
/// Kick and bass fundamentals, the part a pulse should follow. Higher and a
/// vocal starts to move it.
const BASS_HZ: f32 = 160.0;

/// Automatic gain: the bands are drawn against a reference that follows the
/// music, not against a fixed level.
///
/// A fixed top put every band of a loud, dense master above it, and the bars
/// sat flat against the ceiling. Instead the reference tracks the loudest
/// band, in decibels -- per-bin levels, not track levels: a full-scale sine is
/// 0 dB in its bin -- and the drawn range hangs from it. Tuning points, to be
/// set by eye against real music.
///
/// The top sits `HEADROOM_DB` above the reference, so the loudest band reads
/// a little under 1 and only a peak the reference has not caught yet reaches
/// the very top. The floor is `RANGE_DB` below the top: narrower than the
/// 60 dB the fixed mapping used, so the bars move more for the same music.
const HEADROOM_DB: f32 = 3.0;
const RANGE_DB: f32 = 45.0;

/// The lowest the reference goes. Silence and a faint hiss stay near the
/// floor instead of being turned up until they fill the picture; anything
/// with a band above it is drawn at full scale, however quietly mastered.
const REFERENCE_MIN_DB: f32 = -40.0;

/// How the reference moves, as rates per second like the meter ballistics.
///
/// Up fast, so a loud passage is followed within a fraction of a second --
/// long enough that it lands as a hit, short enough not to sit pinned. Down
/// slowly, a time constant of about three seconds, so a breakdown is shown
/// as quieter rather than rescaled to full straight away.
const REFERENCE_UP: f32 = 8.0;
const REFERENCE_DOWN: f32 = 0.3;

/// A mild power on the band heights: spreads the top of the range, where
/// dense music crowds, and leaves the floor and the top where they were.
const BAND_CURVE: f32 = 1.4;

/// The same for the channel meters, which read RMS over the window.
const LEVEL_FLOOR_DB: f32 = -48.0;

/// How long the write position may stand still before it counts as silence.
///
/// The callback writes in blocks, so a reader polling faster than blocks
/// arrive will sometimes find nothing new. That is not a pause, and treating
/// it as one would make the bars dip on every other frame.
const STALL_GRACE: f32 = 0.1;

/// The longest step the ballistics take, so a late call is not a jump.
const MAX_STEP: f32 = 0.1;

/// Meter ballistics: rates per second towards the target, rising and falling.
///
/// Fast up so a hit lands on the beat, slow down so it reads as a decay rather
/// than a flicker. The same numbers the design lab drew with, so the real feed
/// moves the way the designs were judged.
const BINS_UP: f32 = 32.0;
const BINS_DOWN: f32 = 7.0;
const LEVELS_UP: f32 = 24.0;
const LEVELS_DOWN: f32 = 3.0;
const ACTIVE_UP: f32 = 6.0;
const ACTIVE_DOWN: f32 = 1.6;

/// The ring the audio callback writes into.
///
/// One per engine, shared by every track, so a gapless handover needs nothing:
/// whichever track is being pulled is the one writing.
pub(crate) struct Tap {
    /// Whether anyone is watching. The callback's only question when nobody is.
    enabled: AtomicBool,
    /// The rate the frames were written at, for placing the bands.
    rate: AtomicU32,
    /// Frames ever written. Wraps, which the masking does not mind.
    written: AtomicUsize,
    /// Each channel as `f32` bits. Atomics rather than plain floats so a racing
    /// copy is merely stale, never undefined.
    left: Box<[AtomicU32; CAPACITY]>,
    right: Box<[AtomicU32; CAPACITY]>,
}

impl Tap {
    pub(crate) fn new() -> Self {
        Self {
            enabled: AtomicBool::new(false),
            rate: AtomicU32::new(crate::transcode::DEFAULT_OUTPUT_RATE),
            written: AtomicUsize::new(0),
            left: Box::new(std::array::from_fn(|_| AtomicU32::new(0))),
            right: Box::new(std::array::from_fn(|_| AtomicU32::new(0))),
        }
    }

    /// One relaxed load: the whole cost of the tap while the visualizer is shut.
    #[inline]
    pub(crate) fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    /// Set when a track is dressed for playback, never on the callback.
    pub(crate) fn set_rate(&self, rate: u32) {
        self.rate.store(rate, Ordering::Relaxed);
    }

    /// Stores one frame. Called on the audio callback.
    ///
    /// Three stores and a load, nothing that can wait or fail. The index is
    /// masked into a fixed-size array, so the bounds check is provably dead
    /// and there is no panic path. The position is published with `Release`
    /// so a reader that sees it also sees the samples behind it -- a plain
    /// store on x86 and a store-release on ARM, neither of which waits.
    ///
    /// One writer is assumed, which the engine guarantees by pulling one track
    /// at a time. Were there ever two, the result would be a garbled picture,
    /// not unsafety: every cell is an atomic.
    #[inline]
    pub(crate) fn push(&self, left: f32, right: f32) {
        let at = self.written.load(Ordering::Relaxed);
        let slot = at & MASK;
        self.left[slot].store(left.to_bits(), Ordering::Relaxed);
        self.right[slot].store(right.to_bits(), Ordering::Relaxed);
        self.written.store(at.wrapping_add(1), Ordering::Release);
    }

    fn rate(&self) -> u32 {
        self.rate.load(Ordering::Relaxed)
    }

    /// Frames written so far, for tests that need to know whether any were.
    #[cfg(test)]
    pub(crate) fn written(&self) -> usize {
        self.written.load(Ordering::Relaxed)
    }

    /// Copies the newest `WINDOW` frames, oldest first, and says how many
    /// frames had been written when it looked.
    ///
    /// Before the ring has filled, the older part of the window is the zeros
    /// it started with, which reads as the silence it was.
    fn copy_latest(&self, left: &mut [f32], right: &mut [f32]) -> usize {
        let written = self.written.load(Ordering::Acquire);
        let start = written.wrapping_sub(WINDOW);
        for (i, (l, r)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
            let slot = start.wrapping_add(i) & MASK;
            *l = f32::from_bits(self.left[slot].load(Ordering::Relaxed));
            *r = f32::from_bits(self.right[slot].load(Ordering::Relaxed));
        }
        written
    }
}

impl Default for Tap {
    fn default() -> Self {
        Self::new()
    }
}

/// The handle a shell holds: turns the tap on and off and reads frames from it.
///
/// Clones share one tap, so it can be handed out once at startup and copied
/// into whatever needs it. Switching it on costs the audio callback one store
/// per frame; off, it costs one relaxed load.
#[derive(Clone)]
pub struct VisualizerFeed {
    tap: Arc<Tap>,
}

impl VisualizerFeed {
    /// A feed of its own, which nothing writes to until an engine is built
    /// around it.
    pub(crate) fn new() -> Self {
        Self {
            tap: Arc::new(Tap::new()),
        }
    }

    pub(crate) fn tap(&self) -> &Arc<Tap> {
        &self.tap
    }

    /// Starts or stops the tap. Only while the visualizer is on screen.
    pub fn set_enabled(&self, on: bool) {
        self.tap.enabled.store(on, Ordering::Relaxed);
    }

    pub fn is_enabled(&self) -> bool {
        self.tap.is_enabled()
    }

    /// The next frame, analysed by `analyser` from the newest window.
    ///
    /// `elapsed` is the time since the previous call, which is what the meter
    /// ballistics move by. The caller owns the analyser so its scratch buffers
    /// and smoothing state live as long as the drawing does, and so two
    /// readers -- should there ever be two -- would not smooth each other.
    pub fn frame(&self, analyser: &mut Analyser, elapsed: Duration) -> VisualizerFrame {
        analyser.analyse(&self.tap, elapsed)
    }
}

/// One picture's worth of analysis.
///
/// The field names are the design lab's `AnalyserFrame`, so a drawing written
/// against the fake there reads the real one unchanged.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VisualizerFrame {
    /// `BANDS` levels, 0..1, low to high, log-spaced.
    pub bins: Vec<f32>,
    /// Channel levels, 0..1, for meters.
    pub left: f32,
    pub right: f32,
    /// The average of every band, 0..1.
    pub energy: f32,
    /// The average of the bands below `BASS_HZ`, 0..1.
    pub bass: f32,
    /// 1 while audio is arriving, falling to 0 when it stops. Multiply motion
    /// by it, so a pause settles the picture instead of freezing it.
    pub active: f32,
    /// `WAVEFORM_POINTS` samples, -1..1, of the window the bands came from:
    /// mono, averaged down, and starting on a rising zero crossing so a
    /// steady tone stands still as on a real scope. All zeros while nothing
    /// arrives. Not smoothed: a scope shows the signal, not a meter.
    pub waveform: Vec<f32>,
}

impl Default for VisualizerFrame {
    fn default() -> Self {
        Self {
            bins: vec![0.0; BANDS],
            left: 0.0,
            right: 0.0,
            energy: 0.0,
            bass: 0.0,
            active: 0.0,
            waveform: vec![0.0; WAVEFORM_POINTS],
        }
    }
}

/// Turns the newest window into a frame, and remembers enough to smooth the
/// next one.
///
/// Everything it needs is allocated here, once; a frame costs a copy, an FFT
/// and a few hundred multiplies, on the reader's thread.
pub struct Analyser {
    fft: RealFft,
    hann: Vec<f32>,
    left: Vec<f32>,
    right: Vec<f32>,
    mono: Vec<f32>,
    /// The scope trigger's low-passed copy of `mono`.
    trigger: Vec<f32>,
    re: Vec<f32>,
    im: Vec<f32>,
    /// Which FFT bins make up each band, for `band_rate`.
    bands: Vec<(usize, usize)>,
    band_rate: u32,
    /// How many of the bands count as bass. Fixed: the edges do not move.
    bass_bands: usize,
    /// The write position at the previous call, if there was one.
    last_written: Option<usize>,
    /// How long the write position has stood still.
    still_for: f32,
    /// The automatic gain's reference, in decibels. Held while nothing
    /// arrives, so a resumed track is drawn at the scale it left; kept across
    /// a new rate too, which is a new device rather than new music.
    reference_db: f32,
    /// The smoothed state, which is also what is handed out.
    frame: VisualizerFrame,
}

impl Analyser {
    pub fn new() -> Self {
        let hann = (0..WINDOW)
            .map(|i| {
                // Periodic rather than symmetric: the window an FFT expects,
                // with a coherent gain of exactly one half.
                0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / WINDOW as f32).cos()
            })
            .collect();
        let bass_bands = (0..BANDS).filter(|&i| band_centre(i) < BASS_HZ).count().max(1);
        Self {
            fft: RealFft::new(WINDOW),
            hann,
            left: vec![0.0; WINDOW],
            right: vec![0.0; WINDOW],
            mono: vec![0.0; WINDOW],
            trigger: vec![0.0; WINDOW],
            re: vec![0.0; WINDOW / 2 + 1],
            im: vec![0.0; WINDOW / 2 + 1],
            bands: Vec::new(),
            band_rate: 0,
            bass_bands,
            last_written: None,
            still_for: f32::INFINITY,
            reference_db: REFERENCE_MIN_DB,
            frame: VisualizerFrame::default(),
        }
    }

    fn analyse(&mut self, tap: &Tap, elapsed: Duration) -> VisualizerFrame {
        let dt = elapsed.as_secs_f32().min(MAX_STEP);

        let written = tap.copy_latest(&mut self.left, &mut self.right);
        // The first call has nothing to compare with, so it counts as still:
        // whatever is in the ring may be from before the last pause, and a
        // stale spectrum flashing up when the visualizer opens would be wrong.
        match self.last_written {
            Some(last) if last != written => self.still_for = 0.0,
            _ => self.still_for += dt,
        }
        self.last_written = Some(written);
        let arriving = self.still_for < STALL_GRACE;

        let rate = tap.rate();
        if rate != self.band_rate {
            self.bands = band_ranges(rate);
            self.band_rate = rate;
        }

        // Targets: what the window says, or silence when nothing is arriving.
        let mut bands = [0.0f32; BANDS];
        let (mut left, mut right) = (0.0, 0.0);
        if arriving {
            left = level(&self.left);
            right = level(&self.right);

            for (i, m) in self.mono.iter_mut().enumerate() {
                *m = 0.5 * (self.left[i] + self.right[i]);
            }
            // The scope takes the window raw, before the FFT's taper.
            waveform(&self.mono, rate, &mut self.trigger, &mut self.frame.waveform);
            for (m, h) in self.mono.iter_mut().zip(&self.hann) {
                *m *= h;
            }
            self.fft.forward(&self.mono, &mut self.re, &mut self.im);

            // Back to the amplitude of the sine that would have made each bin:
            // half the energy is in the mirrored bins and the window keeps half
            // of what is left, so a sine of peak A reads A * n / 4.
            let scale = 4.0 / WINDOW as f32;
            for (band, &(start, end)) in bands.iter_mut().zip(&self.bands) {
                // The loudest bin rather than the sum, so a band that happens
                // to span more bins does not read louder for it.
                let peak = (start..end)
                    .map(|k| self.re[k].hypot(self.im[k]) * scale)
                    .fold(0.0f32, f32::max);
                *band = decibels(peak);
            }

            // The reference moves before the bands are placed, so a loud
            // window is already partly followed in the frame that brings it.
            let loudest = bands.iter().fold(REFERENCE_MIN_DB, |m, &db| m.max(db));
            self.reference_db =
                ballistic(self.reference_db, loudest, dt, REFERENCE_UP, REFERENCE_DOWN);
            let top = self.reference_db + HEADROOM_DB;
            for band in &mut bands {
                *band = unit(*band, top - RANGE_DB, top).powf(BAND_CURVE);
            }
        } else {
            self.frame.waveform.fill(0.0);
        }

        let frame = &mut self.frame;
        for (bin, &target) in frame.bins.iter_mut().zip(&bands) {
            *bin = ballistic(*bin, target, dt, BINS_UP, BINS_DOWN);
        }
        frame.left = ballistic(frame.left, left, dt, LEVELS_UP, LEVELS_DOWN);
        frame.right = ballistic(frame.right, right, dt, LEVELS_UP, LEVELS_DOWN);
        frame.active = ballistic(
            frame.active,
            if arriving { 1.0 } else { 0.0 },
            dt,
            ACTIVE_UP,
            ACTIVE_DOWN,
        );
        frame.energy = frame.bins.iter().sum::<f32>() / BANDS as f32;
        frame.bass = frame.bins[..self.bass_bands].iter().sum::<f32>() / self.bass_bands as f32;

        frame.clone()
    }
}

impl Default for Analyser {
    fn default() -> Self {
        Self::new()
    }
}

/// Eases `current` towards `target`: fast up, slow down, like a meter's
/// ballistics. The lab's `ballistic`, so the two move alike.
fn ballistic(current: f32, target: f32, dt: f32, up: f32, down: f32) -> f32 {
    let rate = if target > current { up } else { down };
    current + (target - current) * (dt * rate).min(1.0)
}

/// The scope's trace from a mono window: `WAVEFORM_POINTS` means of
/// `WAVEFORM_STRIDE` samples each, clamped to -1..1 and rounded.
///
/// It starts on the newest rising zero crossing that leaves room for the
/// whole span, so a steady tone is drawn in the same phase every frame and
/// the trace is as recent as it can be.
///
/// The crossing is chosen on `trigger`, a low-passed copy of the window, and
/// counts only once that copy has been below `-TRIGGER_HYSTERESIS` of its
/// peak since the last one, so busy music triggers on its slow wave's rising
/// edge. The copy lags, so the trace then starts on the raw signal's last
/// rising crossing within that lag. Each mean is centred on its point, so the
/// first one sits on the crossing itself. With no armed crossing it takes
/// the newest raw one, and with no crossing at all -- silence, a DC offset --
/// the newest span as it is.
fn waveform(mono: &[f32], rate: u32, trigger: &mut [f32], out: &mut [f32]) {
    let half = WAVEFORM_STRIDE / 2;
    let first = half.max(1);
    let latest = mono.len() - WAVEFORM_SPAN;
    let rising = |signal: &[f32], s: usize| signal[s - 1] < 0.0 && signal[s] >= 0.0;

    let corner = std::f32::consts::TAU * TRIGGER_CUTOFF_HZ / rate.max(1) as f32;
    let pull = 1.0 - (-corner).exp();
    let mut held = 0.0;
    for (copy, &sample) in trigger.iter_mut().zip(mono) {
        held += pull * (sample - held);
        *copy = held;
    }
    let floor = -TRIGGER_HYSTERESIS * trigger.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let (mut armed, mut edge) = (false, None);
    for s in first..=latest {
        armed |= trigger[s - 1] < floor;
        if armed && rising(trigger, s) {
            edge = Some(s);
            armed = false;
        }
    }

    let start = match edge {
        // A one-pole low-pass lags by at most 1 / corner samples; twice that is room enough.
        Some(at) => (at.saturating_sub((2.0 / corner) as usize).max(first)..=at)
            .rev()
            .find(|&s| rising(mono, s))
            .unwrap_or(at),
        None => (first..=latest).rev().find(|&s| rising(mono, s)).unwrap_or(latest),
    };
    for (k, point) in out.iter_mut().enumerate() {
        let from = (start + k * WAVEFORM_STRIDE).saturating_sub(half);
        let mean = mono[from..from + WAVEFORM_STRIDE].iter().sum::<f32>() / WAVEFORM_STRIDE as f32;
        // `+ 0.0` turns a rounded -0 into 0, which prints shorter.
        *point = (mean.clamp(-1.0, 1.0) * WAVEFORM_STEPS).round() / WAVEFORM_STEPS + 0.0;
    }
}

/// A channel's RMS over the window, on the meter's 0..1 scale.
fn level(samples: &[f32]) -> f32 {
    let power = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
    to_unit(power.sqrt(), LEVEL_FLOOR_DB, 0.0)
}

/// A linear amplitude placed on a decibel range: `floor` is 0, `top` is 1.
fn to_unit(amplitude: f32, floor: f32, top: f32) -> f32 {
    unit(decibels(amplitude), floor, top)
}

/// A linear amplitude in decibels, with silence at a finite -180.
fn decibels(amplitude: f32) -> f32 {
    20.0 * amplitude.max(1e-9).log10()
}

/// A level in decibels placed on a range: `floor` is 0, `top` is 1.
fn unit(db: f32, floor: f32, top: f32) -> f32 {
    ((db - floor) / (top - floor)).clamp(0.0, 1.0)
}

/// Which FFT bins make up each band at `rate`, as half-open ranges.
///
/// The low bands are narrower than a bin -- 30 Hz to 33 Hz against 23 Hz bins
/// at 48 kHz -- so they would hold no bin at all. Those take the bin nearest
/// their centre instead, which draws the bottom of the spectrum as a few steps
/// rather than a run of empty bars. Bin 0 is never used: it is DC, an offset
/// rather than a sound.
fn band_ranges(rate: u32) -> Vec<(usize, usize)> {
    let bin_hz = rate.max(1) as f32 / WINDOW as f32;
    let last = WINDOW / 2;
    (0..BANDS)
        .map(|i| {
            let start = ((band_edge(i as f32) / bin_hz).ceil() as usize).clamp(1, last);
            let end = ((band_edge(i as f32 + 1.0) / bin_hz).ceil() as usize).clamp(1, last + 1);
            if start < end {
                (start, end)
            } else {
                let nearest = ((band_centre(i) / bin_hz).round() as usize).clamp(1, last);
                (nearest, nearest + 1)
            }
        })
        .collect()
}

/// The centre of band `i`, in hertz: the geometric middle of its edges.
fn band_centre(i: usize) -> f32 {
    band_edge(i as f32 + 0.5)
}

/// The band a frequency falls in, for tests that check where a tone landed.
#[cfg(test)]
pub(crate) fn band_of(freq: f32) -> usize {
    (0..BANDS)
        .find(|&i| band_edge(i as f32) <= freq && freq < band_edge(i as f32 + 1.0))
        .expect("the frequency is inside the analysed span")
}

/// Where band boundary `i` falls, with 0 the bottom of the lowest band and
/// `BANDS` the top of the highest.
fn band_edge(i: f32) -> f32 {
    LOWEST_HZ * (HIGHEST_HZ / LOWEST_HZ).powf(i / BANDS as f32)
}

/// A radix-2 FFT of real input, of one fixed power-of-two size.
///
/// Hand-written rather than a crate: one size, forward only, a couple of
/// hundred lines including the tests that pin it, against a dependency that
/// every shell -- Android included -- would have to build.
///
/// Real input is packed two samples to a complex point, transformed at half
/// the size, and unpacked: half the work of transforming the real signal as
/// complex numbers with zero imaginary parts.
pub(crate) struct RealFft {
    n: usize,
    /// `e^(-2 pi i k / n)` for `k` in `0..n/2`, as cosine and sine parts.
    cos: Vec<f32>,
    sin: Vec<f32>,
    /// Bit-reversed order for the half-size transform.
    reversed: Vec<usize>,
    /// The half-size transform, worked in place.
    zr: Vec<f32>,
    zi: Vec<f32>,
}

impl RealFft {
    pub(crate) fn new(n: usize) -> Self {
        assert!(n.is_power_of_two() && n >= 4, "an FFT of {n} points is not radix-2");
        let half = n / 2;
        let (cos, sin) = (0..half)
            .map(|k| {
                let angle = -std::f64::consts::TAU * k as f64 / n as f64;
                (angle.cos() as f32, angle.sin() as f32)
            })
            .unzip();
        let bits = half.trailing_zeros();
        let reversed = (0..half)
            .map(|i| if bits == 0 { 0 } else { i.reverse_bits() >> (usize::BITS - bits) })
            .collect();
        Self {
            n,
            cos,
            sin,
            reversed,
            zr: vec![0.0; half],
            zi: vec![0.0; half],
        }
    }

    /// The first `n/2 + 1` bins of the transform of `input`; the rest mirror
    /// them, as they always do for real input. Unscaled: a DC of 1 reads `n`.
    pub(crate) fn forward(&mut self, input: &[f32], re: &mut [f32], im: &mut [f32]) {
        let n = self.n;
        let half = n / 2;
        assert!(input.len() == n && re.len() > half && im.len() > half);

        // Pack: even samples real, odd samples imaginary, in bit-reversed
        // order so the butterflies below can work in place.
        for (i, &j) in self.reversed.iter().enumerate() {
            self.zr[j] = input[2 * i];
            self.zi[j] = input[2 * i + 1];
        }

        // Iterative radix-2, decimation in time. A stage of length `len` wants
        // `e^(-2 pi i j / len)`, which is entry `j * n / len` of the table.
        let mut len = 2;
        while len <= half {
            let stride = n / len;
            for start in (0..half).step_by(len) {
                for j in 0..len / 2 {
                    let (wr, wi) = (self.cos[j * stride], self.sin[j * stride]);
                    let (a, b) = (start + j, start + j + len / 2);
                    let tr = self.zr[b] * wr - self.zi[b] * wi;
                    let ti = self.zr[b] * wi + self.zi[b] * wr;
                    self.zr[b] = self.zr[a] - tr;
                    self.zi[b] = self.zi[a] - ti;
                    self.zr[a] += tr;
                    self.zi[a] += ti;
                }
            }
            len *= 2;
        }

        // Unpack. `Z[k]` and the conjugate of `Z[half - k]` separate into the
        // transforms of the even samples, `E`, and the odd ones, `O`; the real
        // signal's bin is then `E + w^k O`.
        re[0] = self.zr[0] + self.zi[0];
        im[0] = 0.0;
        re[half] = self.zr[0] - self.zi[0];
        im[half] = 0.0;
        for k in 1..half {
            let (ar, ai) = (self.zr[k], self.zi[k]);
            let (br, bi) = (self.zr[half - k], self.zi[half - k]);
            let (er, ei) = (0.5 * (ar + br), 0.5 * (ai - bi));
            let (or, oi) = (0.5 * (ai + bi), -0.5 * (ar - br));
            let (wr, wi) = (self.cos[k], self.sin[k]);
            re[k] = er + wr * or - wi * oi;
            im[k] = ei + wr * oi + wi * or;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn close(got: f32, want: f32, tolerance: f32) -> bool {
        (got - want).abs() <= tolerance
    }

    /// A constant is all frequency zero: `n` there and nothing anywhere else.
    #[test]
    fn the_transform_of_a_constant_is_all_in_bin_zero() {
        let n = 64;
        let mut fft = RealFft::new(n);
        let (mut re, mut im) = (vec![0.0; n / 2 + 1], vec![0.0; n / 2 + 1]);
        fft.forward(&vec![1.0; n], &mut re, &mut im);

        assert!(close(re[0], n as f32, 1e-4), "bin 0 read {} + {}i", re[0], im[0]);
        for k in 1..=n / 2 {
            assert!(
                close(re[k], 0.0, 1e-4) && close(im[k], 0.0, 1e-4),
                "bin {k} read {} + {}i for a constant",
                re[k],
                im[k],
            );
        }
    }

    /// A cosine that fits a whole number of cycles is one real bin of `n/2`,
    /// and a sine the same bin rotated to `-n/2` imaginary. Both, because the
    /// unpacking step is exactly where a sign or a swapped part goes wrong.
    #[test]
    fn a_whole_cycle_tone_is_one_bin() {
        let n = 256;
        let mut fft = RealFft::new(n);
        let (mut re, mut im) = (vec![0.0; n / 2 + 1], vec![0.0; n / 2 + 1]);
        for bin in [1usize, 5, 37, n / 2 - 1] {
            // Reduced modulo `n` before it becomes a float: the raw product
            // reaches hundreds of radians, where f32 `sin` itself is off by
            // more than the tolerance and the test would be measuring that.
            let phase = |i: usize| std::f32::consts::TAU * ((bin * i) % n) as f32 / n as f32;

            let cosine: Vec<f32> = (0..n).map(|i| phase(i).cos()).collect();
            fft.forward(&cosine, &mut re, &mut im);
            for k in 0..=n / 2 {
                let want = if k == bin { n as f32 / 2.0 } else { 0.0 };
                assert!(
                    close(re[k], want, 1e-3) && close(im[k], 0.0, 1e-3),
                    "cosine at bin {bin}: bin {k} read {} + {}i, wanted {want}",
                    re[k],
                    im[k],
                );
            }

            let sine: Vec<f32> = (0..n).map(|i| phase(i).sin()).collect();
            fft.forward(&sine, &mut re, &mut im);
            for k in 0..=n / 2 {
                let want = if k == bin { -(n as f32) / 2.0 } else { 0.0 };
                assert!(
                    close(re[k], 0.0, 1e-3) && close(im[k], want, 1e-3),
                    "sine at bin {bin}: bin {k} read {} + {}i, wanted {want}i",
                    re[k],
                    im[k],
                );
            }
        }
    }

    /// Against the definition, on a signal with no structure to hide behind.
    #[test]
    fn the_transform_matches_a_direct_dft() {
        let n = 128;
        // Deterministic noise: a sum of incommensurate sines and a step.
        let input: Vec<f32> = (0..n)
            .map(|i| {
                let x = i as f32;
                (x * 0.37).sin() + 0.5 * (x * 1.91).cos() + if i < 40 { 0.25 } else { -0.1 }
            })
            .collect();
        let mut fft = RealFft::new(n);
        let (mut re, mut im) = (vec![0.0; n / 2 + 1], vec![0.0; n / 2 + 1]);
        fft.forward(&input, &mut re, &mut im);

        for k in 0..=n / 2 {
            let (mut want_re, mut want_im) = (0.0f64, 0.0f64);
            for (i, &x) in input.iter().enumerate() {
                let angle = -std::f64::consts::TAU * (k * i) as f64 / n as f64;
                want_re += x as f64 * angle.cos();
                want_im += x as f64 * angle.sin();
            }
            assert!(
                close(re[k], want_re as f32, 1e-3) && close(im[k], want_im as f32, 1e-3),
                "bin {k}: {} + {}i against the DFT's {want_re} + {want_im}i",
                re[k],
                im[k],
            );
        }
    }

    fn feed_at(rate: u32) -> VisualizerFeed {
        let feed = VisualizerFeed::new();
        feed.tap().set_rate(rate);
        feed.set_enabled(true);
        feed
    }

    fn push_tone(tap: &Tap, freq: f32, left_peak: f32, right_peak: f32, frames: usize) {
        for i in 0..frames {
            let s = (std::f32::consts::TAU * freq * i as f32 / RATE as f32).sin();
            tap.push(s * left_peak, s * right_peak);
        }
    }

    /// Nobody reading is the normal state, and the callback must not notice.
    /// Many times the ring's length goes in with no reader at all, every write
    /// returns, and what is there afterwards is the newest audio in order.
    #[test]
    fn writes_never_wait_for_a_reader() {
        let tap = Tap::new();
        let total = CAPACITY * 10 + 123;
        for i in 0..total {
            tap.push(i as f32, -(i as f32));
        }
        assert_eq!(tap.written(), total, "frames were lost");

        let (mut left, mut right) = (vec![0.0; WINDOW], vec![0.0; WINDOW]);
        let written = tap.copy_latest(&mut left, &mut right);
        assert_eq!(written, total);
        for (k, (l, r)) in left.iter().zip(&right).enumerate() {
            let want = (total - WINDOW + k) as f32;
            assert_eq!((*l, *r), (want, -want), "frame {k} of the window is out of order");
        }
    }

    /// Clones are one feed: a switch flipped through one is seen by all.
    #[test]
    fn every_clone_of_the_feed_is_the_same_tap() {
        let feed = VisualizerFeed::new();
        let held_by_the_shell = feed.clone();
        held_by_the_shell.set_enabled(true);
        assert!(feed.is_enabled() && feed.tap().is_enabled());
        held_by_the_shell.set_enabled(false);
        assert!(!feed.is_enabled());
    }

    /// The baseline a reader starts from: nothing it has not seen arrive.
    fn primed(feed: &VisualizerFeed) -> Analyser {
        let mut analyser = Analyser::new();
        feed.frame(&mut analyser, Duration::ZERO);
        analyser
    }

    #[test]
    fn a_tone_lights_its_own_band() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        push_tone(feed.tap(), 1_000.0, 0.5, 0.5, WINDOW * 2);
        let frame = feed.frame(&mut analyser, Duration::from_millis(100));

        let loudest = (0..BANDS)
            .max_by(|&a, &b| frame.bins[a].total_cmp(&frame.bins[b]))
            .unwrap();
        assert_eq!(loudest, band_of(1_000.0), "bins: {:?}", frame.bins);
        assert!(frame.bins[loudest] > 0.9, "the tone's band read {}", frame.bins[loudest]);
        assert!(frame.active > 0.0, "audio arrived and active read {}", frame.active);
    }

    /// One channel alone reads on that meter and not the other.
    #[test]
    fn a_left_only_signal_reads_left() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        push_tone(feed.tap(), 440.0, 0.5, 0.0, WINDOW * 2);
        let frame = feed.frame(&mut analyser, Duration::from_millis(100));

        assert!(frame.left > 0.5, "left read {}", frame.left);
        assert!(frame.right < 0.01, "right read {} with nothing in it", frame.right);
    }

    /// A paused, stopped or starved player stops moving the write position,
    /// and the picture must settle rather than freeze on the last window.
    #[test]
    fn the_frame_settles_when_audio_stops_arriving() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        let step = Duration::from_secs_f32(1.0 / 30.0);

        // Playing: a few frames with audio arriving between them.
        for _ in 0..10 {
            push_tone(feed.tap(), 1_000.0, 0.5, 0.5, RATE as usize / 30);
            feed.frame(&mut analyser, step);
        }
        let playing = feed.frame(&mut analyser, step);
        assert!(playing.active > 0.8 && playing.left > 0.5, "never got going: {playing:?}");

        // Then nothing more, for four seconds of frames.
        let mut last = playing;
        for _ in 0..120 {
            last = feed.frame(&mut analyser, step);
        }
        assert!(last.active < 0.01, "active stayed at {}", last.active);
        assert!(last.left < 0.01 && last.right < 0.01, "levels stayed up: {last:?}");
        let tallest = last.bins.iter().fold(0.0f32, |m, b| m.max(*b));
        assert!(tallest < 0.01, "a band stayed at {tallest}");
    }

    /// Rising zero crossings in a waveform: how many cycles it shows.
    fn cycles(waveform: &[f32]) -> usize {
        waveform.windows(2).filter(|p| p[0] < 0.0 && p[1] >= 0.0).count()
    }

    fn extent(waveform: &[f32]) -> (f32, f32) {
        waveform
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &s| (lo.min(s), hi.max(s)))
    }

    /// A steady tone is drawn as itself: the fixed count of points, starting
    /// on its rising edge, at its own height, one cycle every 48 samples (12
    /// points), about 21 of them across the 1024 samples the trace spans.
    #[test]
    fn a_sine_draws_its_own_wave_from_a_rising_edge() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        push_tone(feed.tap(), 1_000.0, 0.5, 0.5, WINDOW * 2);
        let frame = feed.frame(&mut analyser, Duration::from_millis(100));
        let wave = &frame.waveform;

        assert_eq!(wave.len(), WAVEFORM_POINTS);
        assert!(close(wave[0], 0.0, 0.08) && wave[1] > wave[0], "starts at {:?}", &wave[..4]);
        // A mean of four samples of a 48-sample cycle keeps 99 % of the peak.
        let (lo, hi) = extent(wave);
        assert!(close(hi, 0.5, 0.02) && close(lo, -0.5, 0.02), "the tone spans {lo}..{hi}");
        for k in 0..WAVEFORM_POINTS - 12 {
            assert!(close(wave[k], wave[k + 12], 0.01), "point {k} does not repeat: {wave:?}");
        }
        assert!((20..=22).contains(&cycles(wave)), "{} cycles: {wave:?}", cycles(wave));
    }

    /// Music is a slow wave with fast ones riding on it, and near the slow
    /// wave's falling edge the fast ones cross zero going up as well. The
    /// trigger must ignore those, or the trace flips between the slow wave's
    /// two edges from frame to frame: every frame starts on its rising half.
    #[test]
    fn a_busy_signal_triggers_on_its_slow_rising_edge() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        let per_frame = RATE as usize / FPS;
        let mut i = 0usize;
        for _ in 0..WINDOW * 2 / per_frame + 12 {
            for _ in 0..per_frame {
                let t = i as f32 / RATE as f32;
                let s = 0.5 * (std::f32::consts::TAU * 200.0 * t).sin()
                    + 0.15 * (std::f32::consts::TAU * 5_000.0 * t).sin();
                feed.tap().push(s, s);
                i += 1;
            }
            let frame = feed.frame(&mut analyser, Duration::from_millis(33));
            if i < WINDOW * 2 {
                continue;
            }
            // A 200 Hz cycle is 60 points; its rising half is the first 30.
            let head = frame.waveform[..25].iter().sum::<f32>() / 25.0;
            assert!(head > 0.15, "frame at sample {i} starts on a falling edge: {:?}", &frame.waveform[..30]);
        }
    }

    /// Mono is the mean of the two channels, so one channel alone is drawn at
    /// half its height, and opposite channels cancel.
    #[test]
    fn the_waveform_is_the_mean_of_the_channels() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        push_tone(feed.tap(), 440.0, 0.8, 0.0, WINDOW * 2);
        let frame = feed.frame(&mut analyser, Duration::from_millis(100));
        let (lo, hi) = extent(&frame.waveform);
        assert!(close(hi, 0.4, 0.02) && close(lo, -0.4, 0.02), "left alone spans {lo}..{hi}");

        push_tone(feed.tap(), 440.0, 0.8, -0.8, WINDOW * 2);
        let frame = feed.frame(&mut analyser, Duration::from_millis(16));
        assert!(frame.waveform.iter().all(|&s| s == 0.0), "opposites drew {:?}", frame.waveform);
    }

    /// Digital silence is a flat line, and so is a pause: no stale window is
    /// left standing once the audio stops arriving.
    #[test]
    fn silence_and_a_pause_draw_a_flat_line() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        (0..WINDOW * 2).for_each(|_| feed.tap().push(0.0, 0.0));
        let silent = feed.frame(&mut analyser, Duration::from_millis(100));
        assert_eq!(silent.waveform.len(), WAVEFORM_POINTS);
        assert!(silent.waveform.iter().all(|&s| s == 0.0), "silence drew {:?}", silent.waveform);

        push_tone(feed.tap(), 1_000.0, 0.5, 0.5, WINDOW * 2);
        let playing = feed.frame(&mut analyser, Duration::from_millis(16));
        assert!(extent(&playing.waveform).1 > 0.4, "never drew the tone");
        let paused = feed.frame(&mut analyser, Duration::from_millis(200));
        assert!(paused.waveform.iter().all(|&s| s == 0.0), "a pause kept {:?}", paused.waveform);
        assert_eq!(VisualizerFrame::default().waveform, vec![0.0; WAVEFORM_POINTS]);
    }

    /// Audio past full scale -- a hot master, a decoder's overshoot -- is
    /// drawn clipped at the scope's edge: flat tops at exactly 1 and -1, never
    /// beyond, and still the tone's cycles between them.
    #[test]
    fn a_clipped_signal_stays_inside_one() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        push_tone(feed.tap(), 1_000.0, 2.0, 2.0, WINDOW * 2);
        let frame = feed.frame(&mut analyser, Duration::from_millis(100));
        let wave = &frame.waveform;

        assert_eq!(wave.len(), WAVEFORM_POINTS);
        assert_eq!(extent(wave), (-1.0, 1.0), "a clipped tone left the range");
        let tops = wave.iter().filter(|&&s| s == 1.0).count();
        let bottoms = wave.iter().filter(|&&s| s == -1.0).count();
        // A sine at twice full scale is past it two thirds of the time.
        assert!(tops > WAVEFORM_POINTS / 5 && bottoms > WAVEFORM_POINTS / 5, "{tops} tops, {bottoms} bottoms");
        assert!((20..=22).contains(&cycles(wave)), "{} cycles: {wave:?}", cycles(wave));
    }

    /// Polling faster than the callback writes is not a pause.
    #[test]
    fn a_reader_polling_between_writes_does_not_dip() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        push_tone(feed.tap(), 1_000.0, 0.5, 0.5, WINDOW * 2);
        let first = feed.frame(&mut analyser, Duration::from_millis(100));
        // Two polls with nothing new, inside the grace.
        let second = feed.frame(&mut analyser, Duration::from_millis(16));
        let third = feed.frame(&mut analyser, Duration::from_millis(16));

        let band = band_of(1_000.0);
        assert!(first.bins[band] > 0.9);
        assert_eq!(second.bins[band], first.bins[band], "a fast poll dipped the bars");
        assert_eq!(third.left, first.left, "a fast poll dipped the meter");
    }

    /// The picture's own pace: thirty frames a second, each with the audio
    /// that arrived since the last.
    const FPS: usize = 30;

    /// Dense music, as far as the bands can tell: a tone at every band's
    /// centre, loud in the bass and tilted down towards the top the way real
    /// mixes are, with scattered phases so the sum is not one click at zero.
    ///
    /// Oscillators rather than `sin` per sample, so seconds of it stay cheap in
    /// a debug build; f64, so they do not drift over those seconds.
    struct Dense {
        /// Per tone: the phasor's two parts, its rotation per frame, its peak.
        tones: Vec<(f64, f64, f64, f64, f64)>,
    }

    impl Dense {
        /// The loudest tone peaks at -6 dBFS, the highest at about -22.
        fn new() -> Self {
            let tones = (0..BANDS)
                .map(|i| {
                    let freq = band_centre(i) as f64;
                    let step = std::f64::consts::TAU * freq / RATE as f64;
                    let phase = i as f64 * 2.399_963; // the golden angle
                    let peak = 0.5 * (LOWEST_HZ as f64 / freq).powf(0.3);
                    (phase.cos(), phase.sin(), step.cos(), step.sin(), peak)
                })
                .collect();
            Self { tones }
        }

        fn push(&mut self, tap: &Tap, gain: f32, frames: usize) {
            for _ in 0..frames {
                let mut sum = 0.0f64;
                for (re, im, c, s, peak) in self.tones.iter_mut() {
                    sum += *im * *peak;
                    (*re, *im) = (*re * *c - *im * *s, *re * *s + *im * *c);
                }
                let s = sum as f32 * gain;
                tap.push(s, s);
            }
        }
    }

    /// `seconds` of frames, each after `push` has added a frame's worth of
    /// audio, as the shell's loop would see them.
    fn play(
        feed: &VisualizerFeed,
        analyser: &mut Analyser,
        seconds: f32,
        mut push: impl FnMut(&Tap, usize),
    ) -> Vec<VisualizerFrame> {
        let step = Duration::from_secs_f32(1.0 / FPS as f32);
        (0..(seconds * FPS as f32).round() as usize)
            .map(|_| {
                push(feed.tap(), RATE as usize / FPS);
                feed.frame(analyser, step)
            })
            .collect()
    }

    /// Bands at the very top.
    fn pinned(frame: &VisualizerFrame) -> usize {
        frame.bins.iter().filter(|&&b| b >= 0.95).count()
    }

    fn tallest(frame: &VisualizerFrame) -> f32 {
        frame.bins.iter().fold(0.0f32, |m, &b| m.max(b))
    }

    fn spread(frame: &VisualizerFrame) -> f32 {
        tallest(frame) - frame.bins.iter().fold(1.0f32, |m, &b| m.min(b))
    }

    /// At most this many bands may sit at the top once the gain has settled:
    /// a tenth of them, the odd peak the reference has not caught yet.
    const FEW: usize = BANDS / 10;

    /// A loud, dense master is the case that pinned every bar to the top.
    /// Once the gain has followed it, the bars sit below the top and still
    /// show the shape of the spectrum.
    #[test]
    fn a_loud_dense_mix_does_not_pin_the_bars() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        let mut music = Dense::new();
        let frames = play(&feed, &mut analyser, 4.0, |tap, n| music.push(tap, 1.0, n));

        for (i, frame) in frames.iter().enumerate().skip(3 * FPS) {
            assert!(
                pinned(frame) <= FEW,
                "frame {i}: {} of {BANDS} bands at the top: {:?}",
                pinned(frame),
                frame.bins,
            );
            assert!(
                spread(frame) >= 0.3,
                "frame {i}: the bands span only {} -- a flat wall: {:?}",
                spread(frame),
                frame.bins,
            );
        }
    }

    /// A quiet track still moves: at -45 dBFS a tone stands well up.
    #[test]
    fn a_quiet_signal_still_stands_up() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        let peak = 10f32.powf(-45.0 / 20.0);
        let mut at = 0usize;
        let frames = play(&feed, &mut analyser, 4.0, |tap, n| {
            for i in at..at + n {
                let s = (std::f32::consts::TAU * 1_000.0 * (i % RATE as usize) as f32
                    / RATE as f32)
                    .sin();
                tap.push(s * peak, s * peak);
            }
            at += n;
        });

        let last = frames.last().unwrap();
        let band = band_of(1_000.0);
        assert!(last.bins[band] >= 0.5, "a -45 dB tone read {}: {:?}", last.bins[band], last.bins);
    }

    /// A loud passage after a quiet one is a hit: the bars jump on the next
    /// frames, then the gain catches up and they come back off the top.
    #[test]
    fn a_sudden_loud_passage_hits_then_comes_off_the_top() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        let mut music = Dense::new();
        let quiet = play(&feed, &mut analyser, 4.0, |tap, n| music.push(tap, 0.03, n));
        let before = quiet.last().unwrap().energy;

        let loud = play(&feed, &mut analyser, 3.0, |tap, n| music.push(tap, 1.0, n));
        let hit = &loud[2];
        assert!(
            hit.energy > before + 0.15 && tallest(hit) >= 0.99,
            "the passage did not land: energy {} after {before}, tallest {}",
            hit.energy,
            tallest(hit),
        );
        for (i, frame) in loud.iter().enumerate().skip(2 * FPS) {
            assert!(
                pinned(frame) <= FEW,
                "{} s into the loud part, {} bands still at the top: {:?}",
                i as f32 / FPS as f32,
                pinned(frame),
                frame.bins,
            );
        }
    }

    /// A breakdown reads as quieter -- the gain does not leap to rescale it --
    /// and only over several seconds does the picture grow back.
    #[test]
    fn a_breakdown_reads_quieter_before_the_gain_follows() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        let mut music = Dense::new();
        let loud = play(&feed, &mut analyser, 4.0, |tap, n| music.push(tap, 1.0, n));
        let full = loud.last().unwrap().energy;

        let breakdown = play(&feed, &mut analyser, 15.0, |tap, n| music.push(tap, 0.1, n));
        let soon = &breakdown[FPS];
        assert!(
            soon.energy < full - 0.15,
            "a second into a breakdown 20 dB down, energy {} against {full}",
            soon.energy,
        );
        let later = breakdown.last().unwrap();
        assert!(
            (later.energy - full).abs() < 0.1,
            "fifteen seconds on, energy {} has not grown back towards {full}",
            later.energy,
        );
    }

    /// Digital silence after music is silence: nothing for the gain to blow up.
    #[test]
    fn silence_after_music_stays_flat() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        let mut music = Dense::new();
        play(&feed, &mut analyser, 3.0, |tap, n| music.push(tap, 1.0, n));

        let silence = play(&feed, &mut analyser, 8.0, |tap, n| {
            (0..n).for_each(|_| tap.push(0.0, 0.0))
        });
        for (i, frame) in silence.iter().enumerate().skip(2 * FPS) {
            assert!(
                tallest(frame) < 0.01,
                "{} s into silence a band read {}",
                i as f32 / FPS as f32,
                tallest(frame),
            );
        }
    }

    /// A faint hiss -- a fade's tail, a quiet room -- stays near the floor
    /// however long it lasts: the reference has a floor of its own.
    #[test]
    fn a_near_silent_hiss_is_not_blown_up() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        let mut music = Dense::new();
        play(&feed, &mut analyser, 3.0, |tap, n| music.push(tap, 1.0, n));

        // Uniform noise at -60 dBFS RMS, from a fixed xorshift.
        let amplitude = 1e-3 * 3f32.sqrt();
        let mut state = 0x9e37_79b9u32;
        let hiss = play(&feed, &mut analyser, 20.0, |tap, n| {
            for _ in 0..n {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                let s = (state as f32 / u32::MAX as f32 * 2.0 - 1.0) * amplitude;
                tap.push(s, s);
            }
        });
        for frame in &hiss[hiss.len() - FPS..] {
            assert!(tallest(frame) < 0.1, "a -60 dB hiss stood at {}: {:?}", tallest(frame), frame.bins);
        }
    }

    /// A pause keeps the gain: the same track resumed is drawn at the same
    /// scale, not flashed to the top while the reference climbs back. A new
    /// output rate -- another device, the same music -- keeps it too.
    #[test]
    fn a_pause_or_a_new_rate_keeps_the_gain() {
        let feed = feed_at(RATE);
        let mut analyser = primed(&feed);
        let mut music = Dense::new();
        play(&feed, &mut analyser, 4.0, |tap, n| music.push(tap, 1.0, n));

        let paused = play(&feed, &mut analyser, 3.0, |_, _| {});
        assert!(paused.last().unwrap().active < 0.01, "the pause never settled");
        feed.tap().set_rate(44_100);

        let resumed = play(&feed, &mut analyser, 0.5, |tap, n| music.push(tap, 1.0, n));
        for (i, frame) in resumed.iter().enumerate() {
            assert!(
                pinned(frame) <= FEW,
                "frame {i} after resuming: {} bands at the top: {:?}",
                pinned(frame),
                frame.bins,
            );
        }
    }
}
