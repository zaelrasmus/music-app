//! The collapsed sidebar: the icon rail of `src/components/app-sidebar.svelte`.

use gpui::{AnyElement, Context, Div, div, prelude::*, px};

use crate::{app::Prototype, player_bar::PLAYER_BAR_HEIGHT, theme};

/// `ICON_WIDTH` in `src/lib/sidebar.svelte.ts`.
pub const RAIL_WIDTH: f32 = 60.;

const ITEMS: [&str; 5] = ["Library", "Search", "Playlists", "Recently played", "Settings"];

pub fn render(app: &Prototype, cx: &mut Context<Prototype>) -> Div {
    // Centred vertically, as the real rail is, in the space above the player bar.
    div()
        .w(px(RAIL_WIDTH))
        .flex_none()
        .h_full()
        .pb(PLAYER_BAR_HEIGHT)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .children(ITEMS.iter().enumerate().map(|(ix, _label)| {
            let active = ix == app.nav;
            div()
                .id(("rail", ix))
                .group("rail")
                .size(px(40.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(10.))
                .cursor_pointer()
                .text_size(px(17.))
                .when(active, |item| {
                    item.bg(theme::rail_active())
                        .text_color(theme::foreground())
                })
                .when(!active, |item| {
                    item.text_color(theme::muted_foreground()).hover(|style| {
                        style
                            .bg(theme::rail_hover())
                            .text_color(theme::foreground())
                    })
                })
                .transitions(|t| {
                    t.bg(theme::COLOR_TRANSITION)
                        .text_color(theme::COLOR_TRANSITION)
                })
                .on_click(cx.listener(move |app, _, _, cx| app.select_nav(ix, cx)))
                .child(icon(ix, active))
        }))
}

/// Text glyphs from the WGL4 set, which Windows renders without emoji
/// fallback, standing in for the lucide icons. Search is drawn: no glyph in
/// that set reads as a magnifier.
fn icon(ix: usize, active: bool) -> AnyElement {
    match ix {
        0 => "♫".into_any_element(),
        1 => {
            let rest = if active {
                theme::foreground()
            } else {
                theme::muted_foreground()
            };
            div()
                .id("search-ring")
                .size(px(14.))
                .rounded_full()
                .border_2()
                .border_color(rest)
                .group_hover("rail", |style| style.border_color(theme::foreground()))
                .transitions(|t| t.border_color(theme::COLOR_TRANSITION))
                .into_any_element()
        }
        2 => "≡".into_any_element(),
        3 => "○".into_any_element(),
        _ => "⚙".into_any_element(),
    }
}
