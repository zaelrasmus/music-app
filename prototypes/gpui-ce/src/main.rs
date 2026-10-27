mod app;
mod cover;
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
    // Frosted player bar over the list, to measure what the blur costs (T4).
    let frost_bar = std::env::var("PROTO_FROST_BAR").is_ok_and(|v| v == "1");
    let play = std::env::var("PROTO_PLAY")
        .ok()
        .and_then(|v| v.parse::<usize>().ok());
    // Measurement aid (T4): gpui-ce's frame overlay with the draw-time
    // percentiles of the last 1,000 frames. Needs `--features frame-overlay`.
    #[cfg(feature = "frame-overlay")]
    let frame_overlay = std::env::var("PROTO_FRAME_OVERLAY").is_ok_and(|v| v == "1");
    let queue_opacity = std::env::var("PROTO_QUEUE_OPACITY")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .map_or(1., |v| v.clamp(0., 1.));

    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            // The Tauri window is 1180x760 including its own 36px titlebar, so
            // this client area, under the system titlebar, is the same size as
            // the area the real app paints its views into.
            let bounds = Bounds::centered(None, size(px(1180.), px(724.)), cx);
            cx.open_window(
                WindowOptions {
                    titlebar: Some(TitlebarOptions {
                        title: Some("gpui-ce prototype".into()),
                        ..Default::default()
                    }),
                    ..WindowOptions::default().window_bounds(WindowBounds::Windowed(bounds))
                },
                |_window, cx| {
                    #[cfg(feature = "frame-overlay")]
                    if frame_overlay {
                        let window = _window;
                        window.set_debug_frame_overlay_mode(gpui::DebugFrameOverlayMode::Full);
                    }
                    cx.new(|cx| {
                        let mut prototype = Prototype::new(queue_open, queue_opacity);
                        prototype.frost_bar = frost_bar;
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
