use gpui::{
    div, img, point, prelude::FluentBuilder as _, px, svg, Context, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit,
    ParentElement, ScrollWheelEvent, SharedString, StatefulInteractiveElement, Styled, StyledImage,
    Window,
};

use crate::app_state::{PhotoLoadState, PicoViewApp};
use crate::views::{exif_panel, filmstrip, theme, toolbar};

pub fn render_viewer(
    app: &mut PicoViewApp,
    window: &mut Window,
    cx: &mut Context<PicoViewApp>,
) -> impl IntoElement {
    let total = app.photo_list.len();
    let active_index = app.active_index;
    let current_filename = app
        .current_item()
        .map(|i| i.filename.clone())
        .unwrap_or_default();
    let quarter_turns = app.quarter_turns();
    let show_filmstrip = app.show_filmstrip && total > 1;
    let show_exif = app.show_exif;

    let viewport = window.viewport_size();
    let safe_bottom = if show_filmstrip { 168.0 } else { 88.0 };
    let avail_w = (f32::from(viewport.width) - 48.0).max(100.0);
    let avail_h = (f32::from(viewport.height) - 56.0 - safe_bottom).max(100.0);

    let (ambient_bg, display_image, dims_text, error_msg) = match &mut app.current_photo {
        PhotoLoadState::Ready(photo) => {
            let ambient = photo.ambient_bg.clone();
            let render_img = photo.render_image_for_rotation(quarter_turns);
            let (w, h) = photo.display_dimensions(quarter_turns);
            let dims = if w > 0 && h > 0 {
                format!("{w} × {h}")
            } else {
                String::new()
            };
            (Some(ambient), Some((render_img, w, h)), dims, None)
        }
        PhotoLoadState::Error(msg) => (
            app.last_ambient_bg.clone(),
            None,
            String::new(),
            Some(msg.clone()),
        ),
        PhotoLoadState::Loading | PhotoLoadState::Idle => {
            (app.last_ambient_bg.clone(), None, String::new(), None)
        }
    };

    let zoom = app.zoom;
    let pan = app.pan;
    let is_dragging = app.is_dragging_pan;

    div()
        .id("viewer-root")
        .relative()
        .size_full()
        .overflow_hidden()
        .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _, cx| {
            let delta = event.delta.pixel_delta(px(24.0));
            let dy = f32::from(delta.y);
            if dy.abs() > 0.01 {
                let factor = if event.delta.precise() {
                    (1.0 + dy * 0.005).clamp(0.82, 1.22)
                } else if dy > 0.0 {
                    1.15
                } else {
                    1.0 / 1.15
                };
                this.zoom_by(factor, cx);
                cx.notify();
            }
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, _, cx| {
                if event.click_count == 2 {
                    this.toggle_double_click_zoom(cx);
                    cx.notify();
                    return;
                }
                this.is_dragging_pan = true;
                this.drag_start_mouse = event.position;
                this.drag_start_pan = this.pan;
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
            if this.is_dragging_pan {
                let delta = event.position - this.drag_start_mouse;
                this.pan = this.drag_start_pan + delta;
                cx.notify();
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _: &MouseUpEvent, _, cx| {
                if this.is_dragging_pan {
                    this.is_dragging_pan = false;
                    if this.zoom <= 1.0 {
                        this.pan = point(px(0.0), px(0.0));
                    }
                    cx.notify();
                }
            }),
        )
        // Ambient blurred backdrop (blended softly so OS window background blur remains visible)
        .when_some(ambient_bg, |el, bg_img| {
            el.child(
                div()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .opacity(0.28)
                    .child(
                        img(bg_img)
                            .size_full()
                            .object_fit(ObjectFit::Cover),
                    ),
            )
        })
        // Main viewport canvas with safe area padding
        .child(
            div()
                .size_full()
                .pt(px(56.0))
                .pb(px(safe_bottom))
                .px(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .when(zoom > 1.0 && !is_dragging, |el| el.cursor_grab())
                .when(zoom > 1.0 && is_dragging, |el| el.cursor_grabbing())
                .child(if let Some((render_img, w, h)) = display_image {
                    let iw = (w as f32).max(1.0);
                    let ih = (h as f32).max(1.0);
                    let base_scale = (avail_w / iw).min(avail_h / ih).min(1.0);
                    let target_w = iw * base_scale * zoom;
                    let target_h = ih * base_scale * zoom;

                    div()
                        .relative()
                        .left(pan.x)
                        .top(pan.y)
                        .w(px(target_w))
                        .h(px(target_h))
                        .flex_shrink_0()
                        .child(
                            img(render_img)
                                .size_full()
                                .object_fit(ObjectFit::Contain),
                        )
                        .into_any_element()
                } else if let Some(err_msg) = error_msg {
                    div()
                        .px_4()
                        .py_2()
                        .bg(theme::CARD_BG_STRONG)
                        .rounded_lg()
                        .border_1()
                        .border_color(theme::BORDER_DARK)
                        .text_xs()
                        .text_color(theme::TEXT_MUTED)
                        .child(SharedString::from(format!("无法解析或打开该图片格式: {err_msg}")))
                        .into_any_element()
                } else {
                    div().into_any_element()
                }),
        )
        // Top bar
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h_12()
                .px_5()
                .bg(theme::top_bar_gradient_bg())
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .min_w_0()
                        .child(
                            div()
                                .id("viewer-back-btn")
                                .p_1p5()
                                .rounded_md()
                                .cursor_pointer()
                                .hover(|s| s.bg(theme::SURFACE_HOVER))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_viewer(cx);
                                }))
                                .child(
                                    svg()
                                        .path("icons/arrow-left.svg")
                                        .size_5()
                                        .text_color(theme::TEXT_MUTED),
                                ),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(theme::TEXT_PRIMARY)
                                .max_w(px(420.0))
                                .truncate()
                                .child(SharedString::from(current_filename)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_4()
                        .text_xs()
                        .text_color(theme::TEXT_MUTED)
                        .child(SharedString::from(format!(
                            "{} / {}",
                            active_index + 1,
                            total
                        )))
                        .when(!dims_text.is_empty(), |el| {
                            el.child(SharedString::from(dims_text))
                        })
                        .child(
                            div()
                                .id("viewer-close-btn")
                                .p_1p5()
                                .rounded_md()
                                .cursor_pointer()
                                .hover(|s| s.bg(theme::SURFACE_HOVER))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_viewer(cx);
                                }))
                                .child(
                                    svg()
                                        .path("icons/close.svg")
                                        .size_5()
                                        .text_color(theme::TEXT_MUTED),
                                ),
                        ),
                ),
        )
        // Edge navigation buttons
        .when(active_index > 0, |el| {
            el.child(
                div()
                    .id("nav-prev-btn")
                    .absolute()
                    .left_2()
                    .top(px(f32::from(viewport.height) * 0.5 - 24.0))
                    .p_3()
                    .rounded_full()
                    .bg(theme::OVERLAY_BTN_BG)
                    .hover(|s| s.bg(theme::OVERLAY_BTN_HOVER))
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.prev_photo(cx);
                    }))
                    .child(
                        svg()
                            .path("icons/chevron-left.svg")
                            .size_6()
                            .text_color(theme::TEXT_PRIMARY),
                    ),
            )
        })
        .when(active_index + 1 < total, |el| {
            el.child(
                div()
                    .id("nav-next-btn")
                    .absolute()
                    .right_2()
                    .top(px(f32::from(viewport.height) * 0.5 - 24.0))
                    .p_3()
                    .rounded_full()
                    .bg(theme::OVERLAY_BTN_BG)
                    .hover(|s| s.bg(theme::OVERLAY_BTN_HOVER))
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.next_photo(cx);
                    }))
                    .child(
                        svg()
                            .path("icons/chevron-right.svg")
                            .size_6()
                            .text_color(theme::TEXT_PRIMARY),
                    ),
            )
        })
        // Floating EXIF Inspector
        .when(show_exif, |el| {
            if let Some(item) = app.current_item().cloned() {
                el.child(exif_panel::render_exif_panel(
                    &item,
                    app.exif_data.as_ref(),
                    cx,
                ))
            } else {
                el
            }
        })
        // Floating Bottom Filmstrip
        .when(show_filmstrip, |el| {
            el.child(filmstrip::render_filmstrip(app, window, cx))
        })
        // Floating Bottom Toolbar
        .child(toolbar::render_toolbar(app, cx))
}
