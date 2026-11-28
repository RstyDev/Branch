mod components;
mod db;
mod libs;
mod model;
mod windows;

use display_info::DisplayInfo;

use crate::{
    libs::load_logo_path,
    windows::Branch,
};

fn main() -> eframe::Result {
    let path = load_logo_path();

    let mut options = eframe::NativeOptions::default();

    options.viewport = options.viewport.with_maximized(true);
    if let Some(path) = &path {
        let image = image::open(path).expect("Failed to open icon").into_rgba8();

        let (width, height) = image.dimensions();
        options.viewport = options.viewport.with_icon(eframe::egui::IconData {
            rgba: image.into_raw(),
            width,
            height,
        });
    }
    let displays = DisplayInfo::all();
    let projection_position = displays
        .map(|d| d.into_iter().find(|d| !d.is_primary))
        .ok()
        .flatten();
    

    eframe::run_native(
        "Branch",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(Branch::new(
                // String::from("Branch"),
                true,
                projection_position,
                path,
            )))
        }),
    )
}
