use gpui::{
    div, px, svg, Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    SharedString, StatefulInteractiveElement, Styled,
};

use crate::app_state::PicoViewApp;
use crate::views::theme;

pub fn render_toolbar(app: &PicoViewApp, cx: &mut Context<PicoViewApp>) -> impl IntoElement {
    let zoom_pct = format!("{}%", (app.zoom * 100.0).round() as i32);
    let show_filmstrip = app.show_filmstrip;
    let show_exif = app.show_exif;

    div()
        .absolute()
        .bottom_6()
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(
            div()
                .id("floating-toolbar")
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .flex()
                .flex_row()
                .items_center()
                .gap_1()
                .px_3()
                .py_1p5()
                .bg(theme::CARD_BG)
                .border_1()
                .border_color(theme::BORDER_SUBTLE)
                .rounded_full()
                .shadow_2xl()
                // Close / Back
                .child(
                    toolbar_icon_btn("tb-close", "icons/close.svg", false)
                        .on_click(cx.listener(|this, _, _, cx| this.close_viewer(cx))),
                )
                .child(divider())
                // Zoom out / reset / in
                .child(
                    toolbar_icon_btn("tb-zoom-out", "icons/minus.svg", false)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.zoom_by(1.0 / 1.25, cx);
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .id("tb-zoom-reset")
                        .px_2p5()
                        .py_1()
                        .rounded_md()
                        .text_xs()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme::TEXT_PRIMARY)
                        .hover(|s| s.bg(theme::SURFACE_SUBTLE).text_color(theme::TEXT_WHITE))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.reset_viewport(false);
                            cx.notify();
                        }))
                        .child(SharedString::from(zoom_pct)),
                )
                .child(
                    toolbar_icon_btn("tb-zoom-in", "icons/plus.svg", false)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.zoom_by(1.25, cx);
                            cx.notify();
                        })),
                )
                .child(divider())
                // Rotate CCW / CW
                .child(
                    toolbar_icon_btn("tb-rotate-ccw", "icons/rotate-ccw.svg", false)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.rotate_left();
                            cx.notify();
                        })),
                )
                .child(
                    toolbar_icon_btn("tb-rotate-cw", "icons/rotate-cw.svg", false)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.rotate_right();
                            cx.notify();
                        })),
                )
                .child(divider())
                // Filmstrip / EXIF / Copy
                .child(
                    toolbar_icon_btn("tb-filmstrip", "icons/filmstrip.svg", show_filmstrip)
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_filmstrip(cx))),
                )
                .child(
                    toolbar_icon_btn("tb-exif", "icons/info.svg", show_exif)
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_exif(cx))),
                )
                .child(
                    toolbar_icon_btn("tb-copy", "icons/copy.svg", false)
                        .on_click(cx.listener(|this, _, _, cx| this.copy_current_image(cx))),
                )
                .child(divider())
                // Delete to trash
                .child(
                    div()
                        .id("tb-delete")
                        .p_2()
                        .rounded_full()
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::DANGER_BG_HOVER))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.delete_current(window, cx);
                        }))
                        .child(
                            svg()
                                .path("icons/trash.svg")
                                .size_4()
                                .text_color(theme::DANGER_TEXT),
                        ),
                ),
        )
}

fn toolbar_icon_btn(
    id: &'static str,
    icon_path: &'static str,
    active: bool,
) -> gpui::Stateful<gpui::Div> {
    let icon_color = if active {
        theme::ACCENT_BLUE_LIGHT
    } else {
        theme::TEXT_PRIMARY
    };
    let mut btn = div()
        .id(id)
        .p_2()
        .rounded_full()
        .cursor_pointer()
        .hover(|s| s.bg(theme::SURFACE_SUBTLE))
        .child(svg().path(icon_path).size_4().text_color(icon_color));

    if active {
        btn = btn.bg(theme::SURFACE_SUBTLE);
    }
    btn
}

fn divider() -> impl IntoElement {
    div()
        .w(px(1.0))
        .h_4()
        .bg(theme::BORDER_SUBTLE)
        .mx_1()
}
