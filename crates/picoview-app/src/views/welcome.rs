use gpui::{
    div, img, prelude::FluentBuilder as _, px, svg, Context, InteractiveElement, IntoElement,
    ObjectFit, ParentElement, SharedString, StatefulInteractiveElement, Styled, StyledImage,
};
use picoview_core::RecentsStore;

use crate::app_state::{PicoViewApp, ThumbnailState};
use crate::views::theme;

pub fn render_welcome(app: &PicoViewApp, cx: &mut Context<PicoViewApp>) -> impl IntoElement {
    let now_ms = RecentsStore::now_ms();
    let recents: Vec<_> = app.recents.iter().take(6).cloned().collect();

    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_between()
        .px_8()
        .pt_8()
        .pb_10()
        // Top-right close button
        .child(
            div()
                .id("welcome-close")
                .absolute()
                .top_5()
                .right_5()
                .p_2()
                .rounded_full()
                .cursor_pointer()
                .hover(|s| s.bg(theme::SURFACE_HOVER))
                .on_click(cx.listener(|_, _, _, cx| cx.quit()))
                .child(
                    svg()
                        .path("icons/close.svg")
                        .size_5()
                        .text_color(theme::TEXT_MUTED),
                ),
        )
        // Top spacer to keep center card balanced
        .child(div().h_4())
        // Center card
        .child(
            div()
                .flex_1()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .w(px(560.0))
                        .max_w_full()
                        // Picasa-style aperture icon
                        .child(
                            div()
                                .size_20()
                                .rounded_3xl()
                                .bg(theme::CARD_BG_STRONG)
                                .border_1()
                                .border_color(theme::BORDER_SUBTLE)
                                .p_3()
                                .shadow_2xl()
                                .flex()
                                .items_center()
                                .justify_center()
                                .mb_6()
                                .child(
                                    img("app-icon.svg")
                                        .size_full()
                                        .object_fit(ObjectFit::Contain),
                                ),
                        )
                        .child(
                            div()
                                .text_xl()
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme::TEXT_WHITE)
                                .mb_2()
                                .child("PicoView"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme::TEXT_MUTED)
                                .text_center()
                                .max_w(px(360.0))
                                .mb_6()
                                .child("极速轻量的系统看图工具。支持滚轮缩放、左右翻页与胶片导轨。"),
                        )
                        // Primary action button + drag hint
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .mb_10()
                                .child(
                                    div()
                                        .id("pick-file-btn")
                                        .px_4()
                                        .py_2()
                                        .rounded_xl()
                                        .bg(theme::SURFACE_SUBTLE)
                                        .hover(|s| s.bg(theme::SURFACE_HOVER))
                                        .border_1()
                                        .border_color(theme::BORDER_SUBTLE)
                                        .shadow_sm()
                                        .cursor_pointer()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.pick_file(window, cx);
                                        }))
                                        .child(
                                            svg()
                                                .path("icons/image.svg")
                                                .size_4()
                                                .text_color(theme::ACCENT_BLUE_LIGHT),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .text_color(theme::TEXT_WHITE)
                                                .whitespace_nowrap()
                                                .child("选择图片"),
                                        )
                                        .child(kbd_pill(if cfg!(target_os = "macos") {
                                            "⌘O"
                                        } else {
                                            "Ctrl+O"
                                        })),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme::TEXT_DIM)
                                        .whitespace_nowrap()
                                        .child("或直接将图片拖入此窗口"),
                                ),
                        )
                        // Recent History grid
                        .when(!recents.is_empty(), |el| {
                            el.child(
                                div()
                                    .w_full()
                                    .pt_6()
                                    .border_t_1()
                                    .border_color(theme::BORDER_DARK)
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .mb_3()
                                            .px_1()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(theme::TEXT_MUTED)
                                                    .child("近期浏览"),
                                            )
                                            .child(
                                                div()
                                                    .id("clear-recents-btn")
                                                    .text_xs()
                                                    .text_color(theme::TEXT_DIM)
                                                    .hover(|s| s.text_color(theme::TEXT_PRIMARY))
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.clear_recents(cx);
                                                    }))
                                                    .child("清空记录"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .grid()
                                            .grid_cols(3)
                                            .gap_2p5()
                                            .children(recents.into_iter().enumerate().map(
                                                |(idx, item)| {
                                                    let thumb =
                                                        app.thumbnails.get(&item.path).cloned();
                                                    let path_for_click = item.path.clone();
                                                    let rel_time =
                                                        RecentsStore::format_relative_time(
                                                            item.timestamp_ms,
                                                            now_ms,
                                                        );

                                                    div()
                                                        .id(("recent-item", idx))
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap_2p5()
                                                        .p_2()
                                                        .rounded_xl()
                                                        .bg(theme::CARD_BG)
                                                        .hover(|s| {
                                                            s.bg(theme::SURFACE_SUBTLE)
                                                                .border_color(theme::BORDER_SUBTLE)
                                                        })
                                                        .border_1()
                                                        .border_color(theme::BORDER_DARK)
                                                        .cursor_pointer()
                                                        .overflow_hidden()
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                this.open_target(
                                                                    path_for_click.clone().into(),
                                                                    false,
                                                                    cx,
                                                                );
                                                            },
                                                        ))
                                                        .child(
                                                            div()
                                                                .size_10()
                                                                .rounded_lg()
                                                                .bg(theme::BG_MASK)
                                                                .border_1()
                                                                .border_color(theme::BORDER_DARK)
                                                                .overflow_hidden()
                                                                .flex_shrink_0()
                                                                .flex()
                                                                .items_center()
                                                                .justify_center()
                                                                .child(match thumb {
                                                                    Some(ThumbnailState::Ready(
                                                                        render_img,
                                                                    )) => img(render_img)
                                                                        .size_full()
                                                                        .object_fit(
                                                                            ObjectFit::Cover,
                                                                        )
                                                                        .into_any_element(),
                                                                    _ => svg()
                                                                        .path("icons/image.svg")
                                                                        .size_4()
                                                                        .text_color(theme::TEXT_DIM)
                                                                        .into_any_element(),
                                                                }),
                                                        )
                                                        .child(
                                                            div()
                                                                .flex_1()
                                                                .min_w_0()
                                                                .flex()
                                                                .flex_col()
                                                                .child(
                                                                    div()
                                                                        .text_xs()
                                                                        .font_weight(
                                                                            gpui::FontWeight::MEDIUM,
                                                                        )
                                                                        .text_color(
                                                                            theme::TEXT_PRIMARY,
                                                                        )
                                                                        .truncate()
                                                                        .child(SharedString::from(
                                                                            item.filename,
                                                                        )),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .text_size(px(10.0))
                                                                        .text_color(theme::TEXT_DIM)
                                                                        .child(SharedString::from(
                                                                            rel_time,
                                                                        )),
                                                                ),
                                                        )
                                                },
                                            )),
                                    ),
                            )
                        }),
                ),
        )
        // Bottom subtle hints (dedicated footer row so it never clips or overlaps)
        .child(
            div()
                .w_full()
                .pt_4()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap_3()
                .text_size(px(11.0))
                .text_color(theme::TEXT_DIM)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .child("按")
                        .child(kbd_pill("Space"))
                        .child("/")
                        .child(kbd_pill("←"))
                        .child(kbd_pill("→"))
                        .child("翻页"),
                )
                .child(div().flex_shrink_0().child("•"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .child("按")
                        .child(kbd_pill("T"))
                        .child("呼出胶片栏"),
                )
                .child(div().flex_shrink_0().child("•"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .child("按")
                        .child(kbd_pill("Esc"))
                        .child("退出"),
                ),
        )
}

fn kbd_pill(label: &'static str) -> impl IntoElement {
    div()
        .flex_shrink_0()
        .px_1p5()
        .py_0p5()
        .bg(theme::CARD_BG_STRONG)
        .border_1()
        .border_color(theme::BORDER_DARK)
        .rounded_md()
        .text_size(px(10.0))
        .text_color(theme::TEXT_MUTED)
        .whitespace_nowrap()
        .child(label)
}
