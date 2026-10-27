use gpui::{
    App, Bounds, Context, QuitMode, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    rgb, size,
};

struct Prototype;

impl Render for Prototype {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x0f0f12))
            .text_color(rgb(0xe8e8ee))
            .child("gpui-ce prototype")
    }
}

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1200.), px(780.)), cx);
            cx.open_window(
                WindowOptions::default().window_bounds(WindowBounds::Windowed(bounds)),
                |_window, cx| cx.new(|_cx| Prototype),
            )
            .unwrap();
            cx.activate(true);
        });
}
