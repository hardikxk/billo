use gpui::*;
use gpui_platform::application;
use std::path::Path;

struct Hello {
    index: usize
}

impl Hello {
    fn update(&mut self, cx: &mut Context<Self>) {
        self.index = self.index % 5 + 1;
        cx.notify();
    }
}

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("assets/c{}.png", self.index));

        div()
            .flex()
            .window_control_area(WindowControlArea::Drag)
            .items_center()
            .justify_center()
            .bg(rgb(0x0))
            .text_color(rgb(0xafffff))
            .text_xl()
            .size_full()
            .child(
                div()
                .size_full()
                .id("cat")
                .on_any_mouse_down(cx.listener(|this, _, _, cx| this.update(cx)))
                .child(
                    img(path)
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                )
                .cursor_pointer()
            )
    }
}

fn main() {
    application().run(|cx: &mut App|{
        let bounds = Bounds::centered(None, size(px(199.), px(240.)), cx);
        cx.open_window(
            WindowOptions {
                app_id: Some("Billo".into()),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                kind: WindowKind::PopUp,
                window_background: WindowBackgroundAppearance::MicaBackdrop,
                is_resizable: false,
                is_movable: true,
                ..Default::default()
            },
            |_, cx| cx.new(|_cx| Hello {index: 1}),
        )
            .unwrap();
    });
}
