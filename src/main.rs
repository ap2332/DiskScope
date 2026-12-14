#![deny(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod map;
mod shell;

use app::DiskScope;
use diskscope::scan;

fn main() {
    diskscope::i18n::init(shell::system_language());
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    if first.as_deref() == Some(std::ffi::OsStr::new("--scan")) {
        std::process::exit(scan::command(args));
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(diskscope::i18n::tr().window_title())
            .with_inner_size([1160.0, 750.0])
            .with_min_inner_size([700.0, 475.0]),
        ..Default::default()
    };
    if let Err(error) = eframe::run_native(
        "DiskScope",
        options,
        Box::new(move |cc| Ok(Box::new(DiskScope::new(cc, first.map(Into::into))))),
    ) {
        eprintln!("DiskScope: {error}");
        std::process::exit(1);
    }
}
use eframe::egui;
