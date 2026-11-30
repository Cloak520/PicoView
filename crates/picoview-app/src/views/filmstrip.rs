use gpui::{
    div, img, point, prelude::FluentBuilder as _, px, svg, Context, InteractiveElement,
    IntoElement, MouseButton, ObjectFit, ParentElement, ScrollWheelEvent,
    StatefulInteractiveElement, Styled, StyledImage, Window,
};

use crate::app_state::{PicoViewApp, ThumbnailState};
use crate::views::theme;

const FILMSTRIP_MAX_WIDTH: f32 = 896.0;
const THUMB_SIZE_PX: f32 = 56.0;
const THUMB_GAP_PX: f32 = 8.0;
const THUMB_SLOT_PX: f32 = THUMB_SIZE_PX + THUMB_GAP_PX;
const CONTAINER_PAD_PX: f32 = 8.0;

pub fn render_filmstrip(
    app: &mut PicoViewApp,
    window: &Window,
    cx: &mut Context<PicoViewApp>,
) -> impl IntoElement {
    let active_index = app.active_index;
    let total = app.photo_list.len();
    let scroll_handle = app.filmstrip_scroll_handle.clone();

    if app.needs_filmstrip_scroll && total > 0 {
        let viewport_w = f32::from(window.viewport_size().width);
        let content_w = CONTAINER_PAD_PX * 2.0
            + (total as f32) * THUMB_SIZE_PX
            + (total.saturating_sub(1) as f32) * THUMB_GAP_PX;
        let container_w = (viewport_w - 32.0).clamp(120.0, FILMSTRIP_MAX_WIDTH).min(content_w);
        let max_scroll = (content_w - container_w).max(0.0);
        let item_center =
            CONTAINER_PAD_PX + (active_index as f32) * THUMB_SLOT_PX + THUMB_SIZE_PX * 0.5;
        let target_scroll = (item_center - container_w * 0.5).clamp(0.0, max_scroll);
        scroll_handle.set_offset(point(px(-target_scroll), px(0.0)));
        app.needs_filmstrip_scroll = false;
    }

    // Ensure thumbnails are loaded for both active neighborhood and currently scrolled viewport
    let scroll_x = (-f32::from(scroll_handle.offset().x)).max(0.0);
    let visible_start = (scroll_x / THUMB_SLOT_PX).floor() as usize;
    let visible_count = (FILMSTRIP_MAX_WIDTH / THUMB_SLOT_PX).ceil() as usize + 2;
    let visible_end = (visible_start + visible_count).min(total);

    let mut to_load = Vec::new();
    for idx in visible_start.saturating_sub(6)..(visible_end + 6).min(total) {
        to_load.push(app.photo_list[idx].path.clone());
    }
    for idx in active_index.saturating_sub(15)..(active_index + 16).min(total) {
        to_load.push(app.photo_list[idx].path.clone());
    }
    for path in to_load {
        app.ensure_thumbnail(&path, cx);
    }

    div()
        .absolute()
        .bottom_20()
        .left_0()
        .right_0()
        .px_4()
        .flex()
        .justify_center()
        .child(
            div()
                .id("filmstrip-container")
                .max_w(px(FILMSTRIP_MAX_WIDTH))
                .p_2()
                .bg(theme::CARD_BG)
                .border_1()
                .border_color(theme::BORDER_SUBTLE)
                .rounded_2xl()
                .shadow_2xl()
                .overflow_x_scroll()
                .track_scroll(&scroll_handle)
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _, cx| {
                    let delta = event.delta.pixel_delta(px(24.0));
                    let primary = if delta.y.abs() > delta.x.abs() {
                        delta.y
                    } else {
                        delta.x
                    };
                    let current = this.filmstrip_scroll_handle.offset();
                    let max_x = this.filmstrip_scroll_handle.max_offset().width;
                    let next_x = (current.x + primary * 1.5).clamp(-max_x, px(0.0));
                    this.filmstrip_scroll_handle
                        .set_offset(point(next_x, px(0.0)));
                    cx.stop_propagation();
                    cx.notify();
                }))
                .children(app.photo_list.iter().enumerate().map(|(idx, item)| {
                    let is_active = idx == active_index;
                    let is_visible_or_near = idx.abs_diff(active_index) <= 15
                        || (idx >= visible_start.saturating_sub(6) && idx < visible_end + 6);
                    let thumb = if is_visible_or_near {
                        app.thumbnails.get(&item.path).cloned()
                    } else {
                        None
                    };

                    div()
                        .id(("filmstrip-item", idx))
                        .flex_shrink_0()
                        .size(px(56.0))
                        .rounded_xl()
                        .overflow_hidden()
                        .border_2()
                        .cursor_pointer()
                        .when(is_active, |el| {
                            el.border_color(theme::ACCENT_BLUE).shadow_lg()
                        })
                        .when(!is_active, |el| {
                            el.border_color(gpui::transparent_black())
                                .opacity(0.65)
                                .hover(|s| s.opacity(1.0).border_color(theme::BORDER_SUBTLE))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_active_photo(idx, cx);
                        }))
                        .child(match thumb {
                            Some(ThumbnailState::Ready(render_img)) => img(render_img)
                                .size_full()
                                .object_fit(ObjectFit::Cover)
                                .into_any_element(),
                            _ => div()
                                .size_full()
                                .bg(theme::SURFACE_SUBTLE)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    svg()
                                        .path("icons/image.svg")
                                        .size_5()
                                        .text_color(theme::TEXT_DIM),
                                )
                                .into_any_element(),
                        })
                })),
        )
}
