use gpui::{
    div, prelude::FluentBuilder as _, px, svg, Context, InteractiveElement, IntoElement,
    MouseButton, ParentElement, SharedString, StatefulInteractiveElement, Styled,
};
use picoview_core::{format_bytes, ExifData, MediaItem};

use crate::app_state::PicoViewApp;
use crate::views::theme;

pub fn render_exif_panel(
    item: &MediaItem,
    exif: Option<&ExifData>,
    cx: &mut Context<PicoViewApp>,
) -> impl IntoElement {
    let dims = if item.width > 0 && item.height > 0 {
        format!("{} × {}", item.width, item.height)
    } else {
        "未知".to_string()
    };

    div()
        .id("exif-panel")
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .absolute()
        .right_4()
        .top_16()
        .w_80()
        .bg(theme::CARD_BG_STRONG)
        .border_1()
        .border_color(theme::BORDER_SUBTLE)
        .rounded_xl()
        .p_5()
        .shadow_2xl()
        .text_xs()
        .flex()
        .flex_col()
        // Header
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .pb_3()
                .border_b_1()
                .border_color(theme::BORDER_DARK)
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme::TEXT_PRIMARY)
                        .child("属性与 EXIF 信息"),
                )
                .child(
                    div()
                        .id("exif-close-btn")
                        .p_1()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::SURFACE_SUBTLE))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_exif = false;
                            cx.notify();
                        }))
                        .child(
                            svg()
                                .path("icons/close.svg")
                                .size_4()
                                .text_color(theme::TEXT_MUTED),
                        ),
                ),
        )
        // Content
        .child(
            div()
                .mt_4()
                .flex()
                .flex_col()
                .gap_3()
                .child(info_field("文件名称", item.filename.clone()))
                .child(
                    div()
                        .grid()
                        .grid_cols(2)
                        .gap_2()
                        .child(info_field("尺寸分辨率", dims))
                        .child(info_field("文件大小", format_bytes(item.size_bytes))),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(div().text_color(theme::TEXT_DIM).child("文件路径"))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(theme::TEXT_MUTED)
                                .child(SharedString::from(item.path.clone())),
                        ),
                )
                .when_some(exif.cloned(), |el, exif| {
                    let camera = [exif.camera_make.as_deref(), exif.camera_model.as_deref()]
                        .into_iter()
                        .flatten()
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join(" ");

                    el.child(
                        div()
                            .pt_3()
                            .border_t_1()
                            .border_color(theme::BORDER_DARK)
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .when(!camera.is_empty(), |el| {
                                el.child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_0p5()
                                        .child(div().text_color(theme::TEXT_DIM).child("拍摄设备"))
                                        .child(
                                            div()
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .text_color(theme::ACCENT_BLUE_LIGHT)
                                                .child(SharedString::from(camera)),
                                        ),
                                )
                            })
                            .when_some(exif.lens_model, |el, lens| {
                                el.child(info_field("镜头型号", lens))
                            })
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_2()
                                    .py_1p5()
                                    .px_2()
                                    .bg(theme::SURFACE_SUBTLE)
                                    .rounded_lg()
                                    .child(metric_cell(
                                        "光圈",
                                        exif.f_number.unwrap_or_else(|| "--".to_string()),
                                    ))
                                    .child(metric_cell(
                                        "快门",
                                        exif.exposure_time.unwrap_or_else(|| "--".to_string()),
                                    ))
                                    .child(metric_cell(
                                        "ISO",
                                        exif.iso
                                            .map(|v| v.to_string())
                                            .unwrap_or_else(|| "--".to_string()),
                                    )),
                            )
                            .when_some(exif.focal_length, |el, fl| {
                                el.child(kv_row("焦距", fl))
                            })
                            .when_some(exif.date_time_original, |el, dt| {
                                el.child(kv_row("拍摄时间", dt))
                            }),
                    )
                }),
        )
}

fn info_field(label: &'static str, value: String) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .child(div().text_color(theme::TEXT_DIM).child(label))
        .child(
            div()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(theme::TEXT_PRIMARY)
                .child(SharedString::from(value)),
        )
}

fn metric_cell(label: &'static str, value: String) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .text_size(px(10.0))
                .text_color(theme::TEXT_DIM)
                .child(label),
        )
        .child(
            div()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(theme::TEXT_PRIMARY)
                .child(SharedString::from(value)),
        )
}

fn kv_row(label: &'static str, value: String) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .justify_between()
        .child(div().text_color(theme::TEXT_DIM).child(label))
        .child(div().text_color(theme::TEXT_PRIMARY).child(SharedString::from(value)))
}
