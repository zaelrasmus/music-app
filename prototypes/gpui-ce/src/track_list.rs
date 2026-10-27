//! The library view, after `src/components/library-view.svelte`: the header
//! (`page-shell.svelte`, `list-header.svelte`, `search-field.svelte`,
//! `sort-control.svelte`) and the rows (`track-row.svelte`).

use std::ops::Range;

use gpui::{
    Context, Div, FontWeight, SharedString, Stateful, Window, div, prelude::*, px, relative,
    uniform_list,
};

use crate::{
    app::Prototype,
    cover,
    player_bar::PLAYER_BAR_HEIGHT,
    theme,
    tracks::{TRACK_COUNT, format_time, track, track_at_row},
};

/// `ROW_HEIGHT` in `src/lib/virtual.svelte.ts`: 40px of artwork in 12px of padding.
const ROW_HEIGHT: f32 = 64.;
const COVER_SIZE: f32 = 40.;
/// Tailwind radii with this app's `--radius` of 10px.
const RADIUS_MD: f32 = 8.;
const RADIUS_LG: f32 = 10.;

pub fn render(app: &Prototype, cx: &mut Context<Prototype>) -> Div {
    let rows = uniform_list("tracks", TRACK_COUNT, cx.processor(rows))
        .track_scroll(&app.scroll)
        .flex_1()
        .min_h_0()
        .px_5()
        // The real list's 10px scrollbar (`::-webkit-scrollbar` in layout.css)
        // takes width from the rows. None is drawn here; the gutter is kept so
        // the rows are the same width.
        .pr(px(20. + 10.))
        // `pb-8`, plus the frosted player bar when the list runs underneath it.
        .pb(px(32.) + if app.frost_bar { PLAYER_BAR_HEIGHT } else { px(0.) });

    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(header(app.total_label.clone(), cx))
        .child(rows)
}

fn header(total: SharedString, cx: &mut Context<Prototype>) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap_4()
        .px_8()
        .pt_6()
        .pb_4()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(px(28.))
                        .line_height(relative(1.15))
                        .letter_spacing(px(-0.56))
                        .font_weight(FontWeight::BOLD)
                        .child("Library"),
                )
                .child(
                    div()
                        .text_color(theme::muted_foreground())
                        .child(format!("{TRACK_COUNT} songs · {total}")),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    pill("play")
                        .bg(theme::primary())
                        .text_color(theme::primary_foreground())
                        .hover(|style| style.bg(theme::primary_hover()))
                        .on_click(cx.listener(|app, _, _, cx| app.play(TRACK_COUNT - 1, cx)))
                        .child(div().text_size(px(14.)).child("►"))
                        .child("Play"),
                )
                .child(
                    pill("shuffle-all")
                        .border_1()
                        .border_color(theme::border())
                        .hover(|style| style.bg(theme::accent()))
                        .child(div().text_size(px(15.)).child("⇄"))
                        .child("Shuffle"),
                )
                .child(
                    // `Button variant="outline" size="sm"` with `rounded-full`.
                    div()
                        .id("by-artist")
                        .ml_auto()
                        .h(px(32.))
                        .flex()
                        .items_center()
                        .gap_1()
                        .pl(px(6.))
                        .pr(px(10.))
                        .rounded_full()
                        .border_1()
                        .border_color(theme::input())
                        .bg(theme::input_fill())
                        .cursor_pointer()
                        .text_size(px(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .hover(|style| style.bg(theme::input_fill_hover()))
                        .transitions(|t| t.bg(theme::COLOR_TRANSITION))
                        .child(div().w(px(18.)).flex().justify_center().child("☺"))
                        .child("By artist"),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(search_field())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(
                            pill("sort")
                                .pl(px(14.))
                                .pr(px(10.))
                                .gap(px(6.))
                                .border_1()
                                .border_color(theme::border())
                                .hover(|style| style.bg(theme::accent()))
                                .child(
                                    div()
                                        .text_color(theme::muted_foreground())
                                        .font_weight(FontWeight::NORMAL)
                                        .child("Sort"),
                                )
                                .child("Date added")
                                .child(
                                    div()
                                        .text_size(px(9.))
                                        .text_color(theme::muted_foreground())
                                        .child("▼"),
                                ),
                        )
                        .child(
                            pill("direction")
                                .px_3()
                                .gap(px(6.))
                                .border_1()
                                .border_color(theme::border())
                                .font_weight(FontWeight::NORMAL)
                                .text_color(theme::muted_foreground())
                                .hover(|style| {
                                    style.bg(theme::accent()).text_color(theme::foreground())
                                })
                                .child("↓")
                                .child("Newest first"),
                        ),
                ),
        )
}

/// The header's 36px pills: `h-9 rounded-full px-4 text-[13px] font-medium`.
fn pill(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(36.))
        .flex()
        .items_center()
        .gap_2()
        .px_4()
        .rounded_full()
        .cursor_pointer()
        .font_weight(FontWeight::MEDIUM)
        .transitions(|t| {
            t.bg(theme::COLOR_TRANSITION)
                .text_color(theme::COLOR_TRANSITION)
        })
}

/// Static: a placeholder where the real view has a text input.
fn search_field() -> Div {
    div()
        .flex_1()
        .min_w(px(224.))
        .max_w(px(448.))
        .h(px(36.))
        .flex()
        .items_center()
        .gap(px(10.))
        .pl(px(12.))
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(theme::input())
        .bg(theme::input_fill())
        .text_size(px(14.))
        .text_color(theme::muted_foreground())
        .child(
            div()
                .size(px(13.))
                .rounded_full()
                .border_2()
                .border_color(theme::muted_foreground()),
        )
        .child("Search titles and artists…")
}

fn rows(
    app: &mut Prototype,
    range: Range<usize>,
    _window: &mut Window,
    cx: &mut Context<Prototype>,
) -> Vec<Stateful<Div>> {
    range
        .map(|row| {
            let ix = track_at_row(row);
            let data = track(ix);
            let selected = app.selected == Some(ix);
            let current = app.player.track == Some(ix);
            let gradient = cover::gradient(&cover::seed(&data.title, data.artist));

            // The play glyph over the cover and the swap of the duration for the
            // menu dots are revealed by colour, not opacity: see `theme::hidden`.
            let overlay = div()
                .id("overlay")
                .absolute()
                .inset_0()
                .rounded(px(RADIUS_MD))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(14.))
                .transitions(|t| {
                    t.bg(theme::COLOR_TRANSITION)
                        .text_color(theme::COLOR_TRANSITION)
                });
            let overlay = if current {
                overlay
                    .bg(theme::cover_overlay())
                    .text_color(theme::foreground())
                    .child(playing_bars())
            } else {
                overlay
                    .bg(theme::hidden(theme::cover_overlay()))
                    .text_color(theme::hidden(theme::foreground()))
                    .group_hover("row", |style| {
                        style
                            .bg(theme::cover_overlay())
                            .text_color(theme::foreground())
                    })
                    .child(div().pl(px(2.)).child("►"))
            };

            div()
                .id(row)
                .group("row")
                .w_full()
                .h(px(ROW_HEIGHT))
                .flex()
                .items_center()
                .gap_3()
                .pl_3()
                .pr_4()
                .rounded(px(RADIUS_LG))
                .cursor_pointer()
                .map(|row| {
                    if selected {
                        row.bg(theme::row_selected())
                    } else if current {
                        row.bg(theme::row_current())
                    } else {
                        row.hover(|style| style.bg(theme::row_hover()))
                    }
                })
                .transitions(|t| t.bg(theme::COLOR_TRANSITION))
                .on_click(cx.listener(move |app, event: &gpui::ClickEvent, _, cx| {
                    app.click_row(ix, event.click_count(), cx)
                }))
                .child(
                    div()
                        .relative()
                        .size(px(COVER_SIZE))
                        .flex_none()
                        .rounded(px(RADIUS_MD))
                        .bg(gradient)
                        .child(overlay),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .line_height(relative(1.25))
                        .child(
                            div()
                                .truncate()
                                .when(current, |title| title.font_weight(FontWeight::MEDIUM))
                                .child(data.title),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .text_size(px(11.))
                                .text_color(theme::muted_foreground())
                                .child(div().truncate().child(data.artist))
                                // The real row's source badge: a faint dot for a local file.
                                .child(div().text_color(faint_dot()).child("·")),
                        ),
                )
                .child(duration_slot(format_time(data.duration_secs as f32)))
        })
        .collect()
}

/// `ml-8 h-8 w-12`: the duration at rest, the menu button over it on hover.
fn duration_slot(duration: String) -> Div {
    div()
        .ml_8()
        .w(px(48.))
        .h(px(32.))
        .flex_none()
        .relative()
        .child(
            div()
                .id("duration")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_end()
                .pr_2()
                .text_size(px(12.))
                .text_color(theme::muted_foreground())
                .group_hover("row", |style| {
                    style.text_color(theme::hidden(theme::muted_foreground()))
                })
                .transitions(|t| t.text_color(theme::COLOR_TRANSITION))
                .child(duration),
        )
        .child(
            div()
                .id("menu")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_end()
                .pr_2()
                .text_size(px(16.))
                .text_color(theme::hidden(theme::muted_foreground()))
                .group_hover("row", |style| style.text_color(theme::muted_foreground()))
                .transitions(|t| t.text_color(theme::COLOR_TRANSITION))
                .child("···"),
        )
}

/// `text-muted-foreground/50`, by colour alpha rather than opacity.
fn faint_dot() -> gpui::Rgba {
    let mut color = theme::muted_foreground();
    color.alpha = 0.5;
    color
}

/// A still version of `playing-bars.svelte`.
fn playing_bars() -> Div {
    let bar = |height: f32| div().w(px(3.)).h(px(height)).rounded(px(1.)).bg(theme::foreground());
    div()
        .flex()
        .items_end()
        .gap(px(2.))
        .h(px(12.))
        .child(bar(7.))
        .child(bar(12.))
        .child(bar(9.))
}
