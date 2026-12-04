mod components;
mod db;
mod libs;
mod model;
mod windows;

use display_info::DisplayInfo;
use eframe::egui::{self, FontFamily};

use crate::{libs::load_logo_path, windows::Branch};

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
            let mut fonts = egui::FontDefinitions::default();

            fonts.font_data.insert(
                "noto_sans".to_owned(),
                egui::FontData::from_static(include_bytes!(
                    "../assets/Noto_Sans/static/NotoSans-Regular.ttf"
                ))
                .into(),
            );
            fonts.font_data.insert(
                "noto_sans_bold".to_owned(),
                egui::FontData::from_static(include_bytes!(
                    "../assets/Noto_Sans/static/NotoSans-Bold.ttf"
                ))
                .into(),
            );
            fonts.font_data.insert(
                "noto_sans_italic".to_owned(),
                egui::FontData::from_static(include_bytes!(
                    "../assets/Noto_Sans/static/NotoSans-Italic.ttf"
                ))
                .into(),
            );
            fonts.families.insert(
                FontFamily::Name("noto_sans".into()),
                vec!["noto_sans".into()],
            );

            fonts.families.insert(
                FontFamily::Name("noto_sans_bold".into()),
                vec!["noto_sans_bold".into()],
            );
            fonts.families.insert(
                FontFamily::Name("noto_sans_italic".into()),
                vec!["noto_sans_italic".into()],
            );

            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "noto_sans".to_owned());

            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(Branch::new(
                // String::from("Branch"),
                true,
                projection_position,
                path,
            )))
        }),
    )
}
