use gpui::*;
use gpui_platform::application;

struct Hello {
    s: String
}

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x0))
            .text_color(rgb(0xafffff))
            .text_xl()
        .child(format!("apppp {}", self.s))
    }
}

fn main() {
    application().run(|cx: &mut App|{
        let bounds = Bounds::centered(None, size(px(400.), px(300.)), cx);
        cx.open_window(
            WindowOptions {
                app_id: Some("Billo".into()),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Billo".into()),
                ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_cx| Hello {s: "catyy".into()}),
        )
            .unwrap();
    });
}
