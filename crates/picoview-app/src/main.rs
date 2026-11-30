#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_state;
mod assets;
mod image_loader;
mod views;

use std::path::PathBuf;

use gpui::{
    App, AppContext, Application, AsyncApp, Bounds, Entity, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions,
};

use app_state::PicoViewApp;
use assets::EmbeddedAssets;

fn url_to_path(raw: &str) -> Option<PathBuf> {
    if let Some(stripped) = raw.strip_prefix("file://") {
        let decoded = percent_decode(stripped);
        Some(PathBuf::from(decoded))
    } else {
        let p = PathBuf::from(raw);
        p.exists().then_some(p)
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn main() {
    let initial_target = std::env::args()
        .skip(1)
        .find(|arg| !arg.starts_with('-'))
        .map(PathBuf::from);

    let app = Application::new().with_assets(EmbeddedAssets);

    let main_view_holder: std::rc::Rc<
        std::cell::RefCell<Option<(AsyncApp, Entity<PicoViewApp>)>>,
    > = std::rc::Rc::new(std::cell::RefCell::new(None));
    let pending_urls: std::rc::Rc<std::cell::RefCell<Vec<PathBuf>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));

    {
        let holder = main_view_holder.clone();
        let pending = pending_urls.clone();
        app.on_open_urls(move |urls| {
            let paths: Vec<PathBuf> = urls.iter().filter_map(|u| url_to_path(u)).collect();
            if paths.is_empty() {
                return;
            }
            if let Some((async_app, view)) = holder.borrow().clone() {
                async_app
                    .spawn(async move |cx| {
                        if let Some(last) = paths.into_iter().last() {
                            let _ = cx.update_entity(&view, |app, cx| {
                                app.open_target(last, true, cx);
                            });
                        }
                    })
                    .detach();
            } else {
                pending.borrow_mut().extend(paths);
            }
        });
    }

    app.run(move |cx: &mut App| {
        let initial = initial_target.or_else(|| pending_urls.borrow_mut().pop());
        let bounds = WindowBounds::Windowed(Bounds::maximized(None, cx));

        let window_handle = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(bounds),
                    titlebar: None,
                    focus: true,
                    show: true,
                    is_movable: false,
                    is_resizable: false,
                    is_minimizable: false,
                    window_background: if cfg!(target_os = "macos") {
                        WindowBackgroundAppearance::Blurred
                    } else {
                        WindowBackgroundAppearance::Transparent
                    },
                    window_decorations: Some(WindowDecorations::Client),
                    app_id: Some("com.picoview.desktop".to_string()),
                    ..Default::default()
                },
                |window, cx| {
                    let async_app = cx.to_async();
                    let view = cx.new(|cx| PicoViewApp::new(initial, cx));
                    view.read(cx).focus_handle.focus(window);
                    *main_view_holder.borrow_mut() = Some((async_app, view.clone()));
                    view
                },
            )
            .expect("failed to open PicoView GPUI window");

        cx.activate(true);

        // If any URLs arrived via macOS Open With while window was opening, apply them
        let extra_paths: Vec<PathBuf> = pending_urls.borrow_mut().drain(..).collect();
        if let Some(last_path) = extra_paths.into_iter().last() {
            let _ = window_handle.update(cx, |view, _window, cx| {
                view.open_target(last_path, true, cx);
            });
        }
    });
}
