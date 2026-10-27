//! Left navigation, after `src/components/app-sidebar.svelte`.

use gpui::{Context, Div, FontWeight, div, prelude::*, px};

use crate::{app::Prototype, player_bar::PLAYER_BAR_HEIGHT, theme};

const NAV: [(&str, &str); 4] = [
    ("⌂", "Home"),
    ("♫", "Library"),
    ("≡", "Playlists"),
    ("⚙", "Settings"),
];

pub fn render(app: &Prototype, cx: &mut Context<Prototype>) -> Div {
    div()
        .w(px(220.))
        .flex_none()
        .h_full()
        .flex()
        .flex_col()
        .gap(px(2.))
        .px_2()
        .pt_3()
        // Clear of the player bar, which spans the full window width.
        .pb(PLAYER_BAR_HEIGHT)
        .border_r_1()
        .border_color(theme::border())
        .child(
            div()
                .px(px(10.))
                .pb_3()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::muted_foreground())
                .child("MUSIC"),
        )
        .children(NAV.iter().enumerate().map(|(ix, (glyph, label))| {
            let active = ix == app.nav;
            div()
                .id(("nav", ix))
                .h(px(34.))
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(10.))
                .rounded_lg()
                .cursor_pointer()
                .when(active, |item| {
                    item.bg(theme::accent())
                        .text_color(theme::foreground())
                        .font_weight(FontWeight::MEDIUM)
                })
                .when(!active, |item| {
                    item.text_color(theme::muted_foreground()).hover(|style| {
                        style.bg(theme::accent()).text_color(theme::foreground())
                    })
                })
                .transitions(|t| {
                    t.bg(theme::COLOR_TRANSITION)
                        .text_color(theme::COLOR_TRANSITION)
                })
                .on_click(cx.listener(move |app, _, _, cx| app.select_nav(ix, cx)))
                .child(
                    div()
                        .w(px(19.))
                        .flex()
                        .justify_center()
                        .text_size(px(15.))
                        .child(*glyph),
                )
                .child(*label)
        }))
}
