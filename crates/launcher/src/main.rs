//! The Singularity launcher.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod data;
mod logs;
mod pages;
mod picture;
mod play;
mod settings;
mod sound;
mod theme;
mod widgets;
mod window;

use std::sync::Arc;

use eframe::egui;

fn main() -> eframe::Result {
    // For the taskbar and Alt+Tab. The 48 pixel one is drawn bolder, so it survives being shrunk.
    let icon = include_bytes!("../../../assets/icon/48.png");
    let icon = eframe::icon_data::from_png_bytes(icon).expect("the icon is a good PNG");
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Singularity")
            .with_app_id("Singularity")
            .with_icon(icon)
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 620.0])
            .with_decorations(false),
        centered: true,
        ..Default::default()
    };
    if let egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        setup.power_preference = wgpu::PowerPreference::HighPerformance;
        // Reserve graphics memory in small pieces, we only need a few full-screen pictures
        let usual = setup.device_descriptor.clone();
        setup.device_descriptor = Arc::new(move |adapter| wgpu::DeviceDescriptor {
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..usual(adapter)
        });
    }
    eframe::run_native(
        "Singularity",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
