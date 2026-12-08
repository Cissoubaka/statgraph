// A window-only program on Windows: no command window opens with it.
#![windows_subsystem = "windows"]

mod app;
mod model;
mod ui_draw;
mod winshot;

use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut shot: Option<PathBuf> = None;
    let mut open_file: Option<PathBuf> = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" && i + 1 < args.len() {
            shot = Some(PathBuf::from(&args[i + 1]));
            i += 2;
            continue;
        }
        if !args[i].starts_with("--") {
            open_file = Some(PathBuf::from(&args[i]));
        }
        i += 1;
    }

    let mut vp = egui::ViewportBuilder::default()
        .with_inner_size([811.0, 707.0])
        .with_min_inner_size([640.0, 560.0])
        .with_title("StatGraph")
        .with_icon(std::sync::Arc::new(app::window_icon()));
    if shot.is_some() {
        vp = vp.with_active(false);
        #[cfg(windows)]
        {
            vp = vp.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport: vp, ..Default::default() };
    #[cfg(target_os = "macos")]
    if shot.is_some() {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    eframe::run_native(
        "StatGraph",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, shot, open_file)))),
    )
}
