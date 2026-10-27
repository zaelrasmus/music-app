//! The player bar, after `src/components/player-bar.svelte`.

use gpui::{
    Context, Div, FontWeight, Pixels, SharedString, Stateful, div, millis, prelude::*, px,
    relative, rgba,
};

use crate::{
    app::{Prototype, QueuePhase},
    cover, theme,
    tracks::{format_time, track},
};

pub const PLAYER_BAR_HEIGHT: Pixels = px(78.);

pub fn render(app: &Prototype, cx: &mut Context<Prototype>) -> Div {
    let player = &app.player;
    let now_playing = player.track.map(track);
    let total = now_playing
        .as_ref()
        .map_or(0., |t| t.duration_secs as f32);
    let progress = if total > 0. {
        (player.elapsed / total).clamp(0., 1.)
    } else {
        0.
    };

    let surface = div()
        .flex()
        .items_center()
        .gap_4()
        .px_4()
        .border_t_1()
        .border_color(theme::border());
    // Frosted only with `PROTO_FROST_BAR`: the list continues underneath and
    // shows through, blurred. Otherwise opaque, as in the real app.
    let surface = if app.frost_bar {
        surface.bg(theme::frosted()).backdrop_blur(px(theme::FROST_BLUR))
    } else {
        surface.bg(theme::background())
    };
    surface
        // Left: what is playing.
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .size(px(52.))
                        .flex_none()
                        .rounded(px(10.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(22.))
                        .map(|tile| match &now_playing {
                            // `CoverArt` with its glyph: the gradient under a white/45 note.
                            Some(t) => tile
                                .bg(cover::gradient(&cover::seed(&t.title, t.artist)))
                                .text_color(rgba(0xffffff73)),
                            None => tile
                                .bg(theme::muted())
                                .text_color(theme::muted_foreground()),
                        })
                        .child("♫"),
                )
                .child(match &now_playing {
                    Some(t) => div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(t.title.clone()),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(12.))
                                .text_color(theme::muted_foreground())
                                .child(t.artist),
                        ),
                    None => div()
                        .text_color(theme::muted_foreground())
                        .child("Nothing playing"),
                }),
        )
        // Centre: transport over the seek bar. Fixed width, so the controls stay put.
        .child(
            div()
                .w(px(544.))
                .max_w(relative(0.45))
                .flex_none()
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(
                            ghost("shuffle", player.shuffle, "⇄")
                                .on_click(cx.listener(|app, _, _, cx| app.toggle_shuffle(cx))),
                        )
                        .child(
                            ghost("previous", false, "|◄")
                                .on_click(cx.listener(|app, _, _, cx| app.skip(false, cx))),
                        )
                        .child(play_button(app, cx))
                        .child(
                            ghost("next", false, "►|")
                                .on_click(cx.listener(|app, _, _, cx| app.skip(true, cx))),
                        )
                        .child(
                            ghost("repeat", player.repeat, loop_icon("repeat", player.repeat))
                                .on_click(cx.listener(|app, _, _, cx| app.toggle_repeat(cx))),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(time(format_time(player.elapsed)).justify_end())
                        .child(bar(progress, px(4.)).flex_1())
                        .child(time(format_time(total))),
                ),
        )
        // Right: volume and the queue toggle.
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .justify_end()
                .gap_1()
                .child(
                    ghost("mute", false, if player.volume > 0. { "◄)" } else { "◄×" })
                        .on_click(cx.listener(|app, _, _, cx| app.toggle_mute(cx))),
                )
                .child(bar(player.volume, px(3.)).w(px(102.)).flex_none())
                .child(
                    div().ml_2().child(
                        ghost(
                            "queue",
                            app.queue == QueuePhase::Open,
                            "≡",
                        )
                        .on_click(cx.listener(|app, _, _, cx| app.toggle_queue(cx))),
                    ),
                ),
        )
}

/// A 32px ghost button: no fill until hovered, coloured by whether it is on.
///
/// Icons are WGL4 text glyphs: the arrows and media symbols beyond that set came
/// out as colour emoji or as missing-glyph boxes on Windows.
fn ghost(id: &'static str, on: bool, icon: impl IntoElement) -> Stateful<Div> {
    div()
        .id(id)
        .group(id)
        .size(px(32.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .cursor_pointer()
        .text_size(px(15.))
        .when(on, |button| button.text_color(theme::foreground()))
        .when(!on, |button| button.text_color(theme::muted_foreground()))
        .hover(|style| style.bg(theme::accent()).text_color(theme::foreground()))
        .transitions(|t| {
            t.bg(theme::COLOR_TRANSITION)
                .text_color(theme::COLOR_TRANSITION)
        })
        .child(icon)
}

/// A drawn loop, for want of a repeat glyph. Its outline follows the button's
/// hover through the button's group, since a border has no `currentColor`.
fn loop_icon(group: &'static str, on: bool) -> Stateful<Div> {
    let rest = if on {
        theme::foreground()
    } else {
        theme::muted_foreground()
    };
    div()
        .id("icon")
        .w(px(15.))
        .h(px(11.))
        .rounded(px(4.))
        .border_2()
        .border_color(rest)
        .group_hover(group, |style| style.border_color(theme::foreground()))
        .transitions(|t| t.border_color(theme::COLOR_TRANSITION))
}

/// The one solid control.
///
/// The Svelte button is a 36px circle with `hover:scale-105 active:scale-95`, a
/// paint-only transform. gpui-ce has no transforms, so this resizes the circle
/// instead: a fixed 40px slot keeps the neighbours from moving, the circle is
/// centred in it, and its size and glyph size are transitioned between 34px
/// (pressed), 36px (rest) and 38px (hovered). It is a relayout of the slot's
/// contents rather than a GPU transform, and the glyph follows through its text
/// size, so the circle and the glyph are resized separately, not as one image.
fn play_button(app: &Prototype, cx: &mut Context<Prototype>) -> Div {
    let has_track = app.player.track.is_some();
    let glyph = if app.player.playing {
        pause_icon()
    } else {
        // Nudged right, like the Svelte icon's `translate-x-[1px]`.
        div().pl(px(2.)).child("►")
    };
    div()
        .size(px(40.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .id("play")
                .size(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(theme::foreground())
                .text_color(theme::background())
                .text_size(px(14.))
                .when(!has_track, |button| button.opacity(0.5))
                .when(has_track, |button| {
                    button
                        .cursor_pointer()
                        .hover(|style| style.size(px(38.)).text_size(px(15.)))
                        .active(|style| style.size(px(34.)).text_size(px(13.)))
                        .on_click(cx.listener(|app, _, _, cx| app.toggle_play(cx)))
                })
                .transitions(|t| t.size(millis(120)).text_size(millis(120)))
                .child(glyph),
        )
}

/// Two bars, drawn, so pause does not depend on font fallback either.
fn pause_icon() -> Div {
    let bar = || div().w(px(3.)).h(px(12.)).rounded(px(1.)).bg(theme::background());
    div().flex().gap(px(3.)).child(bar()).child(bar())
}

fn time(text: String) -> Div {
    div()
        .w(px(36.))
        .flex_none()
        .flex()
        .text_size(px(11.))
        .text_color(theme::muted_foreground())
        .child(SharedString::from(text))
}

/// A thin track with a white fill, like the Svelte scrub bar at rest.
fn bar(fraction: f32, height: Pixels) -> Div {
    div()
        .h(height)
        .rounded_full()
        .bg(theme::muted())
        .child(
            div()
                .h_full()
                .w(relative(fraction))
                .rounded_full()
                .bg(theme::foreground()),
        )
}
