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
    let mut options = eframe::NativeOptions { viewport: vp, renderer: eframe::Renderer::Glow, ..Default::default() };
    #[cfg(target_os = "macos")]
    if shot.is_some() {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }

    // OpenGL first (sharpest text, see vendor/egui_glow). Some PCs have no usable OpenGL driver
    // (remote desktop, virtual machines, basic display driver): StatGraph then starts with wgpu
    // (DirectX 12 / Vulkan) instead. If neither works, the reason is shown rather than nothing.
    let first = run(options.clone(), shot.clone(), open_file.clone());
    let Err(gl_err) = first else { return Ok(()) };
    options.renderer = eframe::Renderer::Wgpu;
    options.wgpu_options = wgpu_options();
    let second = run(options, shot, open_file);
    if let Err(wgpu_err) = &second {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("StatGraph")
            .set_description(format!(
                "StatGraph ne peut pas ouvrir sa fenêtre : la carte graphique de ce PC n'est pas prise en charge.\n\nOpenGL : {gl_err}\nwgpu : {wgpu_err}"
            ))
            .show();
    }
    second
}

fn run(options: eframe::NativeOptions, shot: Option<PathBuf>, open_file: Option<PathBuf>) -> eframe::Result<()> {
    eframe::run_native(
        "StatGraph",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, shot, open_file)))),
    )
}

/// egui asks wgpu for 8192-pixel textures, which smaller GPUs refuse (7680 on a Raspberry Pi 5):
/// ask only for what this GPU can do.
fn wgpu_options() -> eframe::egui_wgpu::WgpuConfiguration {
    use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup};
    use eframe::wgpu;
    let mut config = WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(setup) = &mut config.wgpu_setup {
        setup.device_descriptor = std::sync::Arc::new(|adapter| wgpu::DeviceDescriptor {
            label: Some("StatGraph wgpu device"),
            required_features: wgpu::Features::default(),
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            memory_hints: wgpu::MemoryHints::default(),
        });
    }
    config
}
