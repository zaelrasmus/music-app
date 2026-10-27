//! The library header and the 10,000-row track list.

use std::ops::Range;

use gpui::{
    Context, Div, FontWeight, SharedString, Stateful, Window, div, prelude::*, px, uniform_list,
};

use crate::{
    app::Prototype,
    player_bar::PLAYER_BAR_HEIGHT,
    theme,
    tracks::{TRACK_COUNT, format_time, track},
};

const ROW_HEIGHT: f32 = 40.;
const NUMBER_WIDTH: f32 = 40.;
const DURATION_WIDTH: f32 = 56.;

pub fn render(app: &Prototype, cx: &mut Context<Prototype>) -> Div {
    let rows = uniform_list("tracks", TRACK_COUNT, cx.processor(rows))
        .track_scroll(&app.scroll)
        .flex_1()
        .min_h_0()
        .px_2()
        // The last rows scroll clear of the frosted player bar instead of ending under it.
        .pb(PLAYER_BAR_HEIGHT);

    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .px_6()
                .pt_6()
                .pb_4()
                .child(
                    div()
                        .text_size(px(28.))
                        .font_weight(FontWeight::BOLD)
                        .child("Library"),
                )
                .child(
                    div()
                        .text_color(theme::muted_foreground())
                        .child("10,000 tracks"),
                ),
        )
        .child(column_header())
        .child(rows)
}

fn column_header() -> Div {
    columns(
        div()
            .mx_2()
            .h(px(32.))
            .border_b_1()
            .border_color(theme::border())
            .text_size(px(11.))
            .text_color(theme::muted_foreground()),
        "#".into(),
        "Title".into(),
        "Artist".into(),
        "Album".into(),
        "Time".into(),
        FontWeight::NORMAL,
    )
}

fn rows(
    app: &mut Prototype,
    range: Range<usize>,
    _window: &mut Window,
    cx: &mut Context<Prototype>,
) -> Vec<Stateful<Div>> {
    range
        .map(|ix| {
            let data = track(ix);
            let selected = app.selected == Some(ix);
            let current = app.player.track == Some(ix);
            let number: SharedString = if current {
                if app.player.playing { "►" } else { "‖" }.into()
            } else {
                (ix + 1).to_string().into()
            };

            let row = div()
                .id(ix)
                .w_full()
                .h(px(ROW_HEIGHT))
                .rounded_lg()
                .cursor_pointer()
                .when(selected, |row| row.bg(theme::muted()))
                .when(!selected, |row| row.hover(|style| style.bg(theme::accent())))
                .transitions(|t| t.bg(theme::COLOR_TRANSITION))
                .on_click(cx.listener(move |app, event: &gpui::ClickEvent, _, cx| {
                    app.click_row(ix, event.click_count(), cx)
                }));

            columns(
                row,
                number,
                data.title.into(),
                data.artist.into(),
                data.album.into(),
                format_time(data.duration_secs as f32).into(),
                if current {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                },
            )
        })
        .collect()
}

/// Lays out the five columns shared by the header and the rows.
fn columns<E: ParentElement + Styled>(
    row: E,
    number: SharedString,
    title: SharedString,
    artist: SharedString,
    album: SharedString,
    duration: SharedString,
    title_weight: FontWeight,
) -> E {
    let muted = |text: SharedString| {
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_color(theme::muted_foreground())
            .child(text)
    };
    row.flex()
        .items_center()
        .gap_4()
        .px_3()
        .child(
            div()
                .w(px(NUMBER_WIDTH))
                .flex_none()
                .flex()
                .justify_end()
                .text_size(px(12.))
                .text_color(theme::muted_foreground())
                .child(number),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(title_weight)
                .child(title),
        )
        .child(muted(artist))
        .child(muted(album))
        .child(
            div()
                .w(px(DURATION_WIDTH))
                .flex_none()
                .flex()
                .justify_end()
                .text_size(px(12.))
                .text_color(theme::muted_foreground())
                .child(duration),
        )
}
