//! SparkPC - Antivirus: a native Rust desktop antivirus utility.
//!
//! Run normally to use the app, or with `--screenshot <file.png>` to render a
//! fixed number of frames, save the window picture and exit (used for checks).

// A GUI app: no console window should ever appear behind the window.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod engine;
mod icon_raster;
mod model;
mod pages;
// These modules are only exercised by the real app, not the tests.
#[cfg_attr(test, allow(dead_code))]
mod startup;
#[cfg_attr(test, allow(dead_code))]
mod shortcuts;
#[cfg_attr(test, allow(dead_code))]
mod addons;
#[cfg_attr(test, allow(dead_code))]
mod realtime;
mod theme;
mod update;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use app::{AegisApp, Page, Shot};

fn main() -> eframe::Result<()> {
    // Drop the previous executable left behind by an in-place update.
    update::clean_previous_version();
    let mut args = std::env::args().skip(1);
    let mut screenshot: Option<PathBuf> = None;
    let mut start_page: Option<Page> = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--screenshot" => {
                if let Some(path) = args.next() {
                    screenshot = Some(PathBuf::from(path));
                }
            }
            "--page" => {
                if let Some(value) = args.next() {
                    start_page = Page::every().find(|p| {
                        p.title().eq_ignore_ascii_case(&value)
                            || format!("{p:?}").eq_ignore_ascii_case(&value)
                    });
                }
            }
            _ => {}
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("SparkPC - Antivirus")
        // The window icon is the shield badge on its navy tile, drawn procedurally.
        .with_icon(egui::IconData {
            rgba: icon_raster::icon_rgba(256),
            width: 256,
            height: 256,
        })
        // The window frame and titlebar are drawn by the app itself, like the
        // original product does, so the native decorations are turned off.
        .with_decorations(false)
        .with_inner_size([1010.0, 674.0])
        .with_min_inner_size([900.0, 600.0]);

    if screenshot.is_some() {
        // Don't take focus, and on Windows stay behind other windows.
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "SparkPC - Antivirus",
        options,
        Box::new(move |cc| {
            let shot = screenshot.map(|path| Shot {
                path,
                frames: 0,
                requested: false,
                saved: Arc::new(AtomicBool::new(false)),
                close_frames: 0,
            });
            let mut a = AegisApp::new(shot);
            theme::setup_style(&cc.egui_ctx, &a.palette, a.settings.light_theme);
            if let Some(page) = start_page {
                a.open(page);
            }
            Ok(Box::new(a))
        }),
    )
}
