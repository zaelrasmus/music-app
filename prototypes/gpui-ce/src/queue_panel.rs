//! The frosted "Up next" panel, floating over the right edge of the track list.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Context, Div, FontWeight, Stateful, div, ease_in_out, millis,
    prelude::*, px,
};

use crate::{
    app::{Prototype, QueuePhase},
    player_bar::PLAYER_BAR_HEIGHT,
    theme,
    tracks::{TRACK_COUNT, format_time, row_of_track, track, track_at_row},
};

pub const QUEUE_FADE: Duration = millis(180);
const PANEL_WIDTH: f32 = 320.;
const UP_NEXT: usize = 14;

/// Fades with `with_animation` rather than `.opacity(..).transitions(..)`.
///
/// An opacity transition on the frosted element itself does run, but element
/// opacity paints the element into an offscreen group, backdrop filter included,
/// so for the whole fade the backdrop is the empty group and the rows behind show
/// through sharp; the blur only appears once opacity is back to exactly 1.0. So
/// the frost and the content are separate layers: the frost animates its blur
/// radius and tint, and only the content (which has no backdrop) uses opacity.
pub fn render(app: &Prototype, cx: &mut Context<Prototype>) -> Option<Stateful<Div>> {
    let opening = match app.queue {
        QueuePhase::Closed => return None,
        QueuePhase::Open => true,
        QueuePhase::Closing => false,
    };
    // A new id restarts an animation, so each toggle gets fresh ones.
    let generation = app.queue_generation;
    let (frost_id, content_id) = if opening {
        (("frost-in", generation), ("content-in", generation))
    } else {
        (("frost-out", generation), ("content-out", generation))
    };
    let hold = app.queue_opacity;
    let visibility = move |delta: f32| if opening { delta * hold } else { (1. - delta) * hold };
    let fade = || Animation::new(QUEUE_FADE).with_easing(ease_in_out);

    let frost = div()
        .absolute()
        .inset_0()
        .border_l_1()
        .with_animation(frost_id, fade(), move |frost, delta| {
            let t = visibility(delta);
            let mut tint = theme::frosted();
            tint.alpha *= t;
            let mut border = theme::border();
            border.alpha *= t;
            frost
                .bg(tint)
                .border_color(border)
                .backdrop_blur(px(theme::FROST_BLUR * t))
        });

    let content = div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(
            div()
                .px_4()
                .pt_4()
                .pb_2()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::muted_foreground())
                .child("UP NEXT"),
        )
        .child(rows(app, opening, cx))
        .with_animation(content_id, fade(), move |content, delta| {
            content.opacity(visibility(delta))
        });

    Some(
        div()
            .id("queue-panel")
            .absolute()
            .top_0()
            .right_0()
            .bottom(PLAYER_BAR_HEIGHT)
            .w(px(PANEL_WIDTH))
            // Only an open panel swallows clicks; a fading one lets them reach the list.
            .when(opening, |panel| panel.occlude())
            .child(frost)
            .child(content),
    )
}

fn rows(app: &Prototype, interactive: bool, cx: &mut Context<Prototype>) -> Div {
    // The rows after the current one, in list order (newest first).
    let first = app
        .player
        .track
        .or(app.selected)
        .map_or(0, |ix| row_of_track(ix) + 1);
    div()
        .flex()
        .flex_col()
        .px_2()
        .overflow_hidden()
        .children((0..UP_NEXT).map(|offset| {
            let ix = track_at_row((first + offset) % TRACK_COUNT);
            let data = track(ix);
            div()
                .id(("queue-row", offset))
                .h(px(48.))
                .flex()
                .items_center()
                .gap_3()
                .px_2()
                .rounded_lg()
                .when(interactive, |row| {
                    row.cursor_pointer()
                        .hover(|style| style.bg(theme::accent()))
                        .on_click(cx.listener(move |app, _, _, cx| app.play(ix, cx)))
                })
                .transitions(|t| t.bg(theme::COLOR_TRANSITION))
                .child(
                    div()
                        .size(px(32.))
                        .flex_none()
                        .rounded_md()
                        .bg(theme::muted()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().truncate().child(data.title))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .text_color(theme::muted_foreground())
                                .child(data.artist),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme::muted_foreground())
                        .child(format_time(data.duration_secs as f32)),
                )
        }))
}
