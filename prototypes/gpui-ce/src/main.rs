mod app;
mod player_bar;
mod queue_panel;
mod sidebar;
mod theme;
mod track_list;
mod tracks;

use gpui::{
    App, Bounds, QuitMode, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};

use crate::app::Prototype;

fn main() {
    // Capture aids: start with the queue panel open, optionally at a fixed opacity
    // (to see the blur inside a partly transparent group, as during the fade), and
    // start playing a given row.
    let queue_open = std::env::var("PROTO_QUEUE_OPEN").is_ok_and(|v| v == "1");
    let play = std::env::var("PROTO_PLAY")
        .ok()
        .and_then(|v| v.parse::<usize>().ok());
    let queue_opacity = std::env::var("PROTO_QUEUE_OPACITY")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .map_or(1., |v| v.clamp(0., 1.));

    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1200.), px(780.)), cx);
            cx.open_window(
                WindowOptions {
                    titlebar: Some(TitlebarOptions {
                        title: Some("gpui-ce prototype".into()),
                        ..Default::default()
                    }),
                    ..WindowOptions::default().window_bounds(WindowBounds::Windowed(bounds))
                },
                |_window, cx| {
                    cx.new(|cx| {
                        let mut prototype = Prototype::new(queue_open, queue_opacity);
                        if let Some(ix) = play {
                            prototype.click_row(ix, 2, cx);
                        }
                        prototype
                    })
                },
            )
            .unwrap();
            cx.activate(true);
        });
}
