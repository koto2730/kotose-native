#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod export;
mod fonts;
mod synth;
mod ui;
mod wav;

use app::KotoseApp;

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 900.0])
            .with_title("kotose"),
        ..Default::default()
    };
    eframe::run_native(
        "kotose",
        native_options,
        Box::new(|cc| {
            fonts::setup(&cc.egui_ctx);
            Ok(Box::new(KotoseApp::new()))
        }),
    )
}
