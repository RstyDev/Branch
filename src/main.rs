mod components;
mod db;
mod libs;
mod model;
mod windows;
use std::rc::Rc;

use display_info::DisplayInfo;
use sqlx::SqlitePool;

use crate::{libs::Pool, windows::Branch};

fn main() -> eframe::Result {
    let mut options = eframe::NativeOptions::default();
    options.viewport = options.viewport.with_maximized(true);
    let displays = DisplayInfo::all().unwrap();
    let projection_position = displays.into_iter().find(|d| !d.is_primary);
    let rt = Rc::new(tokio::runtime::Runtime::new().unwrap());
    let db = rt
        .block_on(SqlitePool::connect("sqlite:./db.sqlite"))
        .expect("Couldn't connect with database");
    let pool = Pool { rt, db };

    eframe::run_native(
        "Branch",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(Branch::new(
                String::from("Branch"),
                true,
                projection_position,
                pool,
            )))
        }),
    )
}
