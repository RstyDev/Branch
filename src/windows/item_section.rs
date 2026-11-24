use eframe::egui::{self, Color32, FontFamily, Label, RichText};

use crate::model::SchItem;

pub struct ItemSection<'a> {
    pub item: &'a SchItem,
}

impl<'a> ItemSection<'a> {
    pub fn ui(&mut self, ui: &mut egui::Ui, text_size: f32, current: usize) {
        // ui.heading("Item Section");
        ui.centered_and_justified(|ui| {
            ui.label(
                RichText::new(match self.item {
                    SchItem::Verse { verses } => verses[current].as_str(),
                    SchItem::Img(path_buf) => path_buf.to_str().unwrap(),
                    SchItem::Song { lyrics, title  } => lyrics[current].1.as_str(),
                })
                .line_height(Some(text_size * 1.5))
                .font(egui::FontId {
                    size: text_size,
                    family: FontFamily::Proportional,
                })
                .strong()
                .color(Color32::WHITE),
            );
        });
    }
}
