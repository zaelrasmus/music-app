//! The root view: owns all state and lays out the window.

use std::time::Duration;

use gpui::{
    Context, IntoElement, Render, SharedString, Task, UniformListScrollHandle, Window, div,
    prelude::*, px,
};

use crate::{
    player_bar::{self, PLAYER_BAR_HEIGHT},
    queue_panel::{self, QUEUE_FADE},
    sidebar, theme,
    tracks::{TRACK_COUNT, row_of_track, total_duration_label, track, track_at_row},
    track_list,
};

const TICK: Duration = Duration::from_millis(250);

pub struct Player {
    pub track: Option<usize>,
    pub playing: bool,
    pub elapsed: f32,
    pub volume: f32,
    pub shuffle: bool,
    pub repeat: bool,
}

/// The queue panel fades out, so it stays mounted for one fade after closing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum QueuePhase {
    Closed,
    Open,
    Closing,
}

pub struct Prototype {
    pub nav: usize,
    pub selected: Option<usize>,
    pub player: Player,
    pub queue: QueuePhase,
    /// Bumped on every toggle, to restart the panel's fade animations.
    pub queue_generation: usize,
    /// Capture aid: a fixed opacity for the open panel (`PROTO_QUEUE_OPACITY`).
    pub queue_opacity: f32,
    pub scroll: UniformListScrollHandle,
    /// The header's "665 hr 13 min", summed once rather than per frame.
    pub total_label: SharedString,
    /// Frosted player bar with the list running underneath (`PROTO_FROST_BAR`).
    /// Off by default: the real bar is opaque and below the list, and a frosted
    /// one costs gpui-ce a blur pass the real app does not pay (T4).
    pub frost_bar: bool,
    ticker: Option<Task<()>>,
}

impl Prototype {
    pub fn new(queue_open: bool, queue_opacity: f32) -> Self {
        Self {
            nav: 0,
            selected: None,
            player: Player {
                track: None,
                playing: false,
                elapsed: 0.,
                volume: 0.7,
                shuffle: false,
                repeat: false,
            },
            queue: if queue_open {
                QueuePhase::Open
            } else {
                QueuePhase::Closed
            },
            queue_generation: 0,
            queue_opacity,
            scroll: UniformListScrollHandle::new(),
            total_label: total_duration_label().into(),
            frost_bar: false,
            ticker: None,
        }
    }

    pub fn select_nav(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.nav = ix;
        cx.notify();
    }

    /// A click selects; a double click, or a click on the selected row, plays.
    pub fn click_row(&mut self, ix: usize, click_count: usize, cx: &mut Context<Self>) {
        if click_count >= 2 || self.selected == Some(ix) {
            self.play(ix, cx);
        }
        self.selected = Some(ix);
        cx.notify();
    }

    pub fn play(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.player.track = Some(ix);
        self.player.elapsed = 0.;
        self.set_playing(true, cx);
    }

    pub fn toggle_play(&mut self, cx: &mut Context<Self>) {
        if self.player.track.is_some() {
            self.set_playing(!self.player.playing, cx);
        }
    }

    pub fn skip(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(current) = self.player.track else {
            return;
        };
        // Like most players, "previous" restarts the track once it is a few seconds in.
        if !forward && self.player.elapsed > 3. {
            self.player.elapsed = 0.;
            cx.notify();
            return;
        }
        // In list order, which is newest first.
        let row = row_of_track(current);
        let next = if forward {
            (row + 1) % TRACK_COUNT
        } else {
            (row + TRACK_COUNT - 1) % TRACK_COUNT
        };
        self.play(track_at_row(next), cx);
    }

    pub fn toggle_shuffle(&mut self, cx: &mut Context<Self>) {
        self.player.shuffle = !self.player.shuffle;
        cx.notify();
    }

    pub fn toggle_repeat(&mut self, cx: &mut Context<Self>) {
        self.player.repeat = !self.player.repeat;
        cx.notify();
    }

    pub fn toggle_mute(&mut self, cx: &mut Context<Self>) {
        self.player.volume = if self.player.volume > 0. { 0. } else { 0.7 };
        cx.notify();
    }

    pub fn toggle_queue(&mut self, cx: &mut Context<Self>) {
        self.queue_generation += 1;
        match self.queue {
            QueuePhase::Closed | QueuePhase::Closing => self.queue = QueuePhase::Open,
            QueuePhase::Open => {
                self.queue = QueuePhase::Closing;
                // Unmount once the fade-out is over, so a hidden panel costs no blur pass.
                let generation = self.queue_generation;
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(QUEUE_FADE * 2).await;
                    this.update(cx, |app, cx| {
                        if app.queue_generation == generation {
                            app.queue = QueuePhase::Closed;
                            cx.notify();
                        }
                    })
                    .ok();
                })
                .detach();
            }
        }
        cx.notify();
    }

    fn set_playing(&mut self, playing: bool, cx: &mut Context<Self>) {
        self.player.playing = playing;
        // The ticker only runs while playing, so a paused window stays idle.
        self.ticker = playing.then(|| {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(TICK).await;
                    if this.update(cx, |app, cx| app.tick(cx)).is_err() {
                        break;
                    }
                }
            })
        });
        cx.notify();
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let Some(current) = self.player.track else {
            return;
        };
        self.player.elapsed += TICK.as_secs_f32();
        if self.player.elapsed >= track(current).duration_secs as f32 {
            if self.player.repeat {
                self.player.elapsed = 0.;
            } else {
                // Replaces the ticker from inside its own update. Dropping a task
                // cancels it at its next await, so the old loop just ends.
                self.skip(true, cx);
                return;
            }
        }
        cx.notify();
    }
}

impl Render for Prototype {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = div()
            .relative()
            .flex()
            .child(sidebar::render(self, cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(track_list::render(self, cx))
                    .children(queue_panel::render(self, cx)),
            );
        let bar = player_bar::render(self, cx).h(PLAYER_BAR_HEIGHT);
        let root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::background())
            .text_color(theme::foreground())
            .text_size(px(13.));

        if self.frost_bar {
            // The list runs to the bottom of the window, under the frosted player
            // bar, which is absolutely positioned over it.
            root.child(body.size_full())
                .child(bar.absolute().left_0().right_0().bottom_0())
        } else {
            // As in the real app: the bar is opaque and below the list.
            root.child(body.flex_1().min_h_0()).child(bar.flex_none())
        }
    }
}
