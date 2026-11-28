use gpui::*;
use gpui_platform::application;
use std::sync::Arc;

struct Hello {
    s: String,
    img: Arc<Image>
}

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .window_control_area(WindowControlArea::Drag)
            .items_center()
            .justify_center()
            .bg(rgb(0x0))
            .text_color(rgb(0xafffff))
            .text_xl()
        .child(format!("apppp {}", self.s))
            .child(
                img(self.img.clone())
                .id("cat")
                .size(px(230.))
                .object_fit(ObjectFit::Contain)
            )
    }
}

fn main() {
    application().run(|cx: &mut App|{
        let bounds = Bounds::centered(None, size(px(400.), px(300.)), cx);
        let temp = {Arc::new(Image::from_bytes(ImageFormat::Png, include_bytes!("../assets/c1.png").to_vec()))};
        cx.open_window(
            WindowOptions {
                app_id: Some("Billo".into()),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                kind: WindowKind::Floating,
                window_background: WindowBackgroundAppearance::MicaBackdrop,
                is_resizable: false,
                is_movable: true,
                ..Default::default()
            },
            |_, cx| cx.new(|_cx| Hello {s: "catyyy".into(), img: temp }),
        )
            .unwrap();
    });
}
